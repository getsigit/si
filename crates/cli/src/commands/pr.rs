use {
    crate::{
        cli::PrCommand,
        context::Ctx,
        git::{self, RepoSlug},
        ui::{self, prompt},
    },
    anyhow::{anyhow, Result},
    sigit_si_api::{MergeMethod, PullBase, State},
};

pub async fn run(ctx: &Ctx, command: PrCommand) -> Result<()> {
    ctx.require_token()?;

    match command {
        PrCommand::List { repo, state } => list(ctx, repo, state).await,
        PrCommand::View { number, repo } => view(ctx, number, repo).await,
        PrCommand::Diff { number, repo } => diff(ctx, number, repo).await,
        PrCommand::Create {
            title,
            head,
            head_repo,
            base,
            stack_on,
            body,
            repo,
        } => create(ctx, title, head, head_repo, base, stack_on, body, repo).await,
        PrCommand::Merge {
            number,
            repo,
            squash,
            yes,
        } => merge(ctx, number, repo, squash, yes).await,
        PrCommand::Checks { number, repo } => checks(ctx, number, repo).await,
        PrCommand::Comment { number, body, repo } => comment(ctx, number, body, repo).await,
    }
}

async fn list(ctx: &Ctx, repo: Option<String>, state: String) -> Result<()> {
    let slug = ctx.resolve_repo(repo)?;
    let state = parse_state(&state)?;
    let pulls = ctx.client.pulls(&slug.to_string(), state).await?;
    ui::emit(ctx.json, &pulls, |pulls| ui::render::pulls(pulls))
}

async fn view(ctx: &Ctx, number: i64, repo: Option<String>) -> Result<()> {
    let slug = ctx.resolve_repo(repo)?;
    let pr = ctx.client.pull(&slug.to_string(), number).await?;
    ui::emit(ctx.json, &pr, ui::render::pull_detail)
}

async fn diff(ctx: &Ctx, number: i64, repo: Option<String>) -> Result<()> {
    let slug = ctx.resolve_repo(repo)?;
    let pr = ctx.client.pull(&slug.to_string(), number).await?;

    match pr.diff {
        Some(diff) => {
            print!("{diff}");
            if let Some(note) = pr.diff_note {
                ui::note(note);
            }
        }
        None => {
            ui::note(
                pr.diff_note
                    .unwrap_or_else(|| "No diff available.".to_string()),
            );
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn create(
    ctx: &Ctx,
    title: String,
    head: Option<String>,
    head_repo: Option<String>,
    base: Option<String>,
    stack_on: Option<i64>,
    body: Option<String>,
    repo: Option<String>,
) -> Result<()> {
    let slug = ctx.resolve_repo(repo)?;
    let head_repo = match head_repo {
        Some(input) => Some(RepoSlug::parse(&input)?.to_string()),
        // A branch taken from this checkout lives in this checkout's repo.
        None if head.is_none() => checkout_repo(ctx).filter(|r| differs(r, &slug)),
        None => None,
    };
    let head = match head {
        Some(head) => head,
        None => git::current_branch(&std::env::current_dir()?)
            .ok_or_else(|| anyhow!("Could not determine the current branch. Pass --head."))?,
    };

    let branch;
    let target = match stack_on {
        Some(number) => PullBase::PullRequest(number),
        None => {
            branch = base.unwrap_or_else(|| "main".to_string());
            // A hint only, so a failed lookup must not stop the pull request.
            // Nothing is stacked unasked: a stack can't be undone.
            if let Ok(open) = ctx.client.pulls(&slug.to_string(), State::Open).await {
                if let Some(below) = open.iter().find(|pr| pr.head == branch) {
                    ui::note(format!(
                        "{branch} is the head of #{n}. Pass --stack-on {n} to stack on it.",
                        n = below.number
                    ));
                }
            }
            PullBase::Branch(&branch)
        }
    };

    let created = ctx
        .client
        .create_pull(
            &slug.to_string(),
            &title,
            &head,
            target,
            body.as_deref(),
            head_repo.as_deref(),
        )
        .await?;

    ui::emit(ctx.json, &created, |created| {
        let stacked = created
            .base_pull_request
            .map(|n| format!(", stacked on #{n}"))
            .unwrap_or_default();
        ui::success(format!("Opened pull request #{}{stacked}.", created.number));
        println!("  {}", created.url);
    })
}

/// The sigit.si repository the current directory is a checkout of, if any.
pub(crate) fn checkout_repo(ctx: &Ctx) -> Option<String> {
    ctx.resolve_repo(None).ok().map(|slug| slug.to_string())
}

/// Whether `checkout` names another repository than `target`. Owner and
/// repository names are case-insensitive on sigit.si.
pub(crate) fn differs(checkout: &str, target: &RepoSlug) -> bool {
    !checkout.eq_ignore_ascii_case(&target.to_string())
}

async fn merge(
    ctx: &Ctx,
    number: i64,
    repo: Option<String>,
    squash: bool,
    yes: bool,
) -> Result<()> {
    let slug = ctx.resolve_repo(repo)?;
    let method = if squash {
        MergeMethod::Squash
    } else {
        MergeMethod::Merge
    };

    if !yes {
        // Answering "no" for a script would exit 0 and read as a merge, and a
        // prompt has no place in --json output.
        if ctx.json || !prompt::is_interactive() {
            return Err(anyhow!(
                "Merging can't be undone. Pass --yes to merge without a confirmation."
            ));
        }
        let pr = ctx.client.pull(&slug.to_string(), number).await?;
        let question = format!(
            "Merge #{number} \"{}\" ({} into {}) on {slug}?",
            pr.title, pr.head, pr.base
        );
        if !prompt::confirm(&question, false)? {
            ui::note("Cancelled.");
            return Ok(());
        }
    }

    let merged = ctx
        .client
        .merge_pull(&slug.owner, &slug.name, number, method)
        .await?;
    ui::emit(ctx.json, &merged, |merged| {
        ui::success(format!(
            "Merged pull request #{} into {}.",
            merged.number, merged.base
        ));
        println!("  {}", merged.url);
    })
}

async fn checks(ctx: &Ctx, number: i64, repo: Option<String>) -> Result<()> {
    let slug = ctx.resolve_repo(repo)?;
    let pr = ctx.client.pull(&slug.to_string(), number).await?;
    let sha = pr
        .head_sha
        .ok_or_else(|| anyhow!("Pull request #{number} has no head commit to check."))?;
    let combined = ctx
        .client
        .combined_status(&slug.owner, &slug.name, &sha)
        .await?;
    ui::emit(ctx.json, &combined, ui::render::combined_status)
}

async fn comment(ctx: &Ctx, number: i64, body: String, repo: Option<String>) -> Result<()> {
    let slug = ctx.resolve_repo(repo)?;
    let comment = ctx
        .client
        .add_comment(&slug.to_string(), number, &body)
        .await?;
    ui::emit(ctx.json, &comment, |comment| {
        ui::success(format!("Commented on #{number}."));
        println!("  {}", comment.url);
    })
}

fn parse_state(input: &str) -> Result<State> {
    match input.to_ascii_lowercase().as_str() {
        "open" => Ok(State::Open),
        "closed" => Ok(State::Closed),
        "merged" => Ok(State::Merged),
        "all" => Ok(State::All),
        other => Err(anyhow!(
            "Unknown state {other:?}. Expected one of: open, closed, merged, all."
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fork_checkout_differs_from_the_target_whatever_the_case() {
        let target = RepoSlug::parse("acme/demo").unwrap();
        assert!(differs("me/demo", &target));
        assert!(!differs("Acme/Demo", &target));
    }
}
