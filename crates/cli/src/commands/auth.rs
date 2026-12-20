use {
    crate::{
        cli::{AuthCommand, GitCredentialOperation},
        config,
        context::Ctx,
        credential,
        hosts::{Hosts, Next},
        ui,
    },
    anyhow::{anyhow, Context, Result},
    sigit_si_api::{account::incomplete_reason, models::AccountStatus, Client},
    std::io::{self, Write},
};

pub async fn run(ctx: &Ctx, command: AuthCommand) -> Result<()> {
    match command {
        AuthCommand::Login { email } => login(ctx, email).await,
        AuthCommand::Logout { user } => logout(ctx, user).await,
        AuthCommand::Switch { user } => switch(ctx, user).await,
        AuthCommand::Status => status(ctx).await,
        AuthCommand::Signup { email } => signup(ctx, email).await,
        AuthCommand::Resend { email } => resend(ctx, email).await,
        AuthCommand::ResetPassword { email } => reset_password(ctx, email).await,
        AuthCommand::DeleteAccount { yes } => delete_account(ctx, yes).await,
        AuthCommand::SetupGit => setup_git(ctx),
        AuthCommand::GitCredential { operation } => git_credential(ctx, operation).await,
    }
}

fn setup_git(ctx: &Ctx) -> Result<()> {
    let exe = std::env::current_exe().context("Could not locate the `si` executable.")?;
    let base_url = ctx.client.base_url();
    credential::setup_global_helper(base_url, &exe)?;
    ui::success(format!(
        "Git will now sign in to {} through `si`.",
        ui::highlight(base_url)
    ));
    Ok(())
}

/// Answer git's credential protocol. `store` and `erase` do nothing, since the
/// password is minted on demand and never kept. Anything this helper can't
/// answer for stays silent so git moves on to the next helper.
async fn git_credential(ctx: &Ctx, operation: GitCredentialOperation) -> Result<()> {
    if !matches!(operation, GitCredentialOperation::Get) {
        return Ok(());
    }

    let request = credential::parse_request(io::stdin().lock());
    if ctx.client.token().is_none() || !credential::is_for_host(&request, ctx.client.base_url()) {
        return Ok(());
    }

    let minted = ctx.client.git_credential().await?;
    let mut stdout = io::stdout().lock();
    stdout.write_all(credential::response(&minted.username, &minted.git_token).as_bytes())?;
    stdout.flush()?;
    Ok(())
}

fn email_or_prompt(email: Option<String>) -> Result<String> {
    match email {
        Some(email) => Ok(email),
        None => ui::prompt::text("Email"),
    }
}

async fn signup(ctx: &Ctx, email: Option<String>) -> Result<()> {
    let email = email_or_prompt(email)?;
    let password = ui::prompt::new_password("Password")?;

    let result = ctx.client.sign_up(&email, &password).await?;
    ui::emit(ctx.json, &result, |result| {
        let message = result["message"]
            .as_str()
            .unwrap_or("Signed up. Check your email to confirm your account.");
        ui::success(message);
        ui::note("Once it is confirmed, run `si auth login`.");
    })
}

async fn resend(ctx: &Ctx, email: Option<String>) -> Result<()> {
    let email = email_or_prompt(email)?;
    ctx.client.resend_confirmation(&email).await?;
    ui::success(format!(
        "If {} has an account that is not confirmed yet, a new email is on its way.",
        ui::highlight(&email)
    ));
    Ok(())
}

async fn reset_password(ctx: &Ctx, email: Option<String>) -> Result<()> {
    let email = email_or_prompt(email)?;
    ctx.client.reset_password(&email).await?;
    ui::success(format!(
        "If {} has an account, reset instructions are on their way.",
        ui::highlight(&email)
    ));
    Ok(())
}

async fn delete_account(ctx: &Ctx, yes: bool) -> Result<()> {
    ctx.require_token()?;

    if !yes {
        let user = ctx.client.user().await?;
        ui::note(format!(
            "This permanently deletes the account {} and everything in it.",
            user.email
        ));
        let typed = ui::prompt::text(&format!("Type {} to confirm", user.email))?;
        if !typed.trim().eq_ignore_ascii_case(&user.email) {
            ui::note("Cancelled.");
            return Ok(());
        }
    }

    let user = ctx.client.user().await?;
    ctx.client.delete_account().await?;
    forget_account(ctx, user.id)?;
    ui::success("Your account was deleted.");
    Ok(())
}

/// A client for the same deployment as `ctx`, signed in with `token`.
fn client_with(ctx: &Ctx, token: &str) -> Result<Client> {
    Ok(Client::new(ctx.environment)?.with_token(token))
}

/// Move a token from the pre-multi-account `token` file into `hosts.json`.
/// Best effort: a token that no longer works, or no network, leaves the file
/// where it is, and it keeps being read as before.
async fn migrate_legacy(ctx: &Ctx) -> Result<()> {
    let host = config::host_key(ctx.environment);
    let (dir, mut hosts) = config::load_hosts(ctx.environment)?;
    // The file can hold a token from before multi-account support, or one a
    // sign-in saved because it could not look the account up. Either way it is
    // the most recent sign-in, so it becomes the active account.
    let Some(token) = config::legacy_token(ctx.environment) else {
        return Ok(());
    };
    let Ok(user) = client_with(ctx, &token)?.user().await else {
        return Ok(());
    };
    hosts
        .host_mut(&host)
        .upsert(user.id, &user.username, &token);
    hosts.save(&dir)?;
    config::clear_legacy_token(ctx.environment)?;
    Ok(())
}

/// Drop an account from `hosts.json`, after the server forgot it.
fn forget_account(ctx: &Ctx, id: i64) -> Result<()> {
    let host = config::host_key(ctx.environment);
    let (dir, mut hosts) = config::load_hosts(ctx.environment)?;
    hosts.host_mut(&host).remove(id);
    hosts.save(&dir)?;
    config::clear_legacy_token(ctx.environment)
}

fn warn_if_token_env() {
    if config::env_token().is_some() {
        ui::note(format!(
            "{} is set and still overrides the active account.",
            config::TOKEN_ENV
        ));
    }
}

async fn login(ctx: &Ctx, email: Option<String>) -> Result<()> {
    let email = match email {
        Some(email) => email,
        None => ui::prompt::text("Email")?,
    };
    let password = ui::prompt::password("Password")?;

    match ctx.client.sign_in(&email, &password).await? {
        AccountStatus::Ready { access_token } => {
            let user = match client_with(ctx, &access_token)?.user().await {
                Ok(user) => user,
                Err(e) => {
                    // Keep the token rather than make the user sign in again.
                    // It is read from the legacy file and moved into
                    // hosts.json by the next `si auth` command.
                    let path = config::write_legacy_token(ctx.environment, &access_token)?;
                    ui::success(format!("Signed in. Token saved to {}.", path.display()));
                    ui::note(format!(
                        "Could not look up the account yet ({e}). Run `si auth status` to finish."
                    ));
                    warn_if_token_env();
                    return Ok(());
                }
            };
            migrate_legacy(ctx).await?;

            let host = config::host_key(ctx.environment);
            let (dir, mut hosts) = config::load_hosts(ctx.environment)?;
            hosts
                .host_mut(&host)
                .upsert(user.id, &user.username, &access_token);
            hosts.save(&dir)?;
            // The old file would otherwise outlive the account it belonged to.
            config::clear_legacy_token(ctx.environment)?;

            ui::success(format!(
                "Signed in as {}. It is now the active account for {host}.",
                ui::highlight(&user.username),
            ));
            warn_if_token_env();
            Ok(())
        }
        AccountStatus::NotFound => Err(anyhow!(
            "No sigit.si account found for {email}. Sign up at https://sigit.si/auth/signup."
        )),
        AccountStatus::Incomplete { status } => Err(anyhow!("{}", incomplete_reason(status))),
    }
}

/// Find an account by username. A miss refreshes every stored username first,
/// since the account may have been renamed since it was last seen.
async fn find_account(ctx: &Ctx, hosts: &mut Hosts, host: &str, name: &str) -> Result<i64> {
    if let Some(id) = hosts.host_mut(host).find_by_username(name) {
        return Ok(id);
    }
    refresh_usernames(ctx, hosts, host).await;
    let config = hosts.host_mut(host);
    config.find_by_username(name).ok_or_else(|| {
        let signed_in = config.usernames().join(", ");
        if signed_in.is_empty() {
            anyhow!("You are not signed in. Run `si auth login` first.")
        } else {
            anyhow!(
                "No account {name} on {host}. Signed in: {signed_in}. \
                 Run `si auth login` to add it."
            )
        }
    })
}

/// Ask the API who each token belongs to and correct the stored label.
async fn refresh_usernames(ctx: &Ctx, hosts: &mut Hosts, host: &str) {
    let tokens: Vec<(i64, String)> = hosts
        .host_mut(host)
        .users
        .iter()
        .map(|(id, a)| (*id, a.oauth_token.clone()))
        .collect();
    for (id, token) in tokens {
        let Ok(client) = client_with(ctx, &token) else {
            continue;
        };
        if let Ok(user) = client.user().await {
            hosts.host_mut(host).relabel(id, &user.username);
        }
    }
}

async fn switch(ctx: &Ctx, user: Option<String>) -> Result<()> {
    migrate_legacy(ctx).await?;
    let host = config::host_key(ctx.environment);
    let (dir, mut hosts) = config::load_hosts(ctx.environment)?;

    let id = match user {
        Some(name) => find_account(ctx, &mut hosts, &host, &name).await?,
        None => match hosts.host_mut(&host).next()? {
            Next::Toggle(id) => id,
            Next::Prompt => {
                let config = hosts.host_mut(&host);
                let ids: Vec<i64> = config.users.keys().copied().collect();
                let labels: Vec<String> = ids
                    .iter()
                    .map(|id| {
                        let name = &config.users[id].username;
                        if config.user == Some(*id) {
                            format!("{name} (active)")
                        } else {
                            name.clone()
                        }
                    })
                    .collect();
                ids[ui::prompt::select("Switch to which account?", &labels)?]
            }
        },
    };

    let config = hosts.host_mut(&host);
    config.set_active(id)?;
    let username = config.users[&id].username.clone();
    hosts.save(&dir)?;

    ui::emit(
        ctx.json,
        &serde_json::json!({ "host": host, "active": username }),
        |_| {
            ui::success(format!(
                "Switched active account for {host} to {}.",
                ui::highlight(&username)
            ));
        },
    )?;
    warn_if_token_env();
    Ok(())
}

async fn logout(ctx: &Ctx, user: Option<String>) -> Result<()> {
    migrate_legacy(ctx).await?;
    let host = config::host_key(ctx.environment);
    let (dir, mut hosts) = config::load_hosts(ctx.environment)?;

    let id = match user {
        Some(name) => Some(find_account(ctx, &mut hosts, &host, &name).await?),
        None => hosts.host_mut(&host).active().map(|(id, _)| id),
    };

    let Some(id) = id else {
        // Nothing stored. A stray legacy file shouldn't block sign-out either.
        config::clear_legacy_token(ctx.environment)?;
        ui::success("Signed out.");
        warn_if_token_env();
        return Ok(());
    };

    let config = hosts.host_mut(&host);
    let account = config.users[&id].clone();
    // Best effort: an expired token must not block removing it locally.
    if let Ok(client) = client_with(ctx, &account.oauth_token) {
        let _ = client.sign_out().await;
    }
    let was_active = config.user == Some(id);
    let next = config.remove(id);
    let next_name = next
        .filter(|_| was_active)
        .map(|id| config.users[&id].username.clone());
    hosts.save(&dir)?;
    config::clear_legacy_token(ctx.environment)?;

    match next_name {
        Some(name) => ui::success(format!(
            "Signed out {}. Switched to {}.",
            ui::highlight(&account.username),
            ui::highlight(&name)
        )),
        None => ui::success(format!("Signed out {}.", ui::highlight(&account.username))),
    }
    warn_if_token_env();
    Ok(())
}

#[derive(serde::Serialize)]
struct AccountRow {
    host: String,
    username: String,
    email: Option<String>,
    active: bool,
    valid: bool,
}

async fn status(ctx: &Ctx) -> Result<()> {
    migrate_legacy(ctx).await?;
    let host = config::host_key(ctx.environment);
    let (dir, mut hosts) = config::load_hosts(ctx.environment)?;
    let env_token = config::env_token();

    let config = hosts.host_mut(&host).clone();
    if config.users.is_empty()
        && env_token.is_none()
        && config::legacy_token(ctx.environment).is_none()
    {
        println!("Not signed in to {host}. Run `si auth login`.");
        return Ok(());
    }

    let mut rows = Vec::new();
    let mut relabelled = false;
    for (id, account) in &config.users {
        let user = client_with(ctx, &account.oauth_token)?.user().await;
        let (username, email, valid) = match user {
            Ok(user) => (user.username, Some(user.email), true),
            Err(e) if e.is_auth_failure() => (account.username.clone(), None, false),
            Err(e) => return Err(e.into()),
        };
        if valid && username != account.username {
            hosts.host_mut(&host).relabel(*id, &username);
            relabelled = true;
        }
        rows.push(AccountRow {
            host: host.clone(),
            username,
            email,
            active: config.user == Some(*id),
            valid,
        });
    }
    if relabelled {
        hosts.save(&dir)?;
    }

    ui::emit(ctx.json, &rows, |rows| {
        for row in rows {
            let mark = if row.active { "✓" } else { "-" };
            let state = match (&row.email, row.valid) {
                (Some(email), _) => format!("<{email}>"),
                (None, _) => format!(
                    "(session expired, run `si auth logout -u {}` and sign in again)",
                    row.username
                ),
            };
            let active = if row.active { " (active)" } else { "" };
            println!(
                "{mark} Logged in to {} as {} {state}{active}",
                row.host,
                ui::highlight(&row.username)
            );
        }
        if env_token.is_some() {
            ui::note(format!(
                "{} is set and overrides the active account.",
                config::TOKEN_ENV
            ));
        }
    })
}
