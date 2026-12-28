//! The `si` command tree.

use {clap::Parser, sigit_si_api::Environment, std::str::FromStr};

#[derive(Parser)]
#[command(name = "si", version, about = "The sigit.si command line interface.")]
pub struct Cli {
    /// Which sigit.si deployment to talk to. Overridden by SIGIT_HOST.
    #[arg(short, long, global = true, env = "SIGIT_ENVIRONMENT", default_value = "production", value_parser = Environment::from_str)]
    pub environment: Environment,

    /// Print machine-readable JSON instead of formatted text, where supported.
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(clap::Subcommand)]
pub enum Command {
    /// Sign in, sign out, and inspect your session.
    #[command(subcommand)]
    Auth(AuthCommand),

    /// Your sigit.si profile.
    Me,

    /// List, create, and inspect repositories.
    #[command(subcommand)]
    Repo(RepoCommand),

    /// List, open, comment on, and merge pull requests.
    #[command(subcommand)]
    Pr(PrCommand),

    /// List, open, and comment on issues.
    #[command(subcommand)]
    Issue(IssueCommand),

    /// Read files and search code in a repository.
    #[command(subcommand)]
    Code(CodeCommand),

    /// Start and follow siGit Code Cloud Agent runs.
    #[command(subcommand)]
    Run(RunCommand),

    /// Publish a repository's default branch as a static site.
    #[command(subcommand)]
    Site(SiteCommand),

    /// Report and read commit statuses, the checks CI shows on a commit.
    #[command(subcommand)]
    Status(StatusCommand),

    /// Manage a repository's deploy webhooks.
    #[command(subcommand)]
    Hook(HookCommand),

    /// Manage siGit Code Cloud Sessions.
    #[command(subcommand)]
    Session(SessionCommand),

    /// Plan, usage, and the hosted billing portal.
    #[command(subcommand)]
    Billing(BillingCommand),

    /// List the models a session can use.
    Models,

    /// Open something on sigit.si in your browser.
    Browse(BrowseArgs),

    /// Call the sigit.si API directly. The escape hatch for anything without
    /// a dedicated command.
    Api(ApiArgs),

    /// Serve these commands to an AI agent as MCP tools over stdio.
    Mcp(McpArgs),
}

#[derive(clap::Subcommand)]
pub enum AuthCommand {
    /// Sign in with your sigit.si email and password.
    Login {
        #[arg(long)]
        email: Option<String>,
    },
    /// Sign out of an account and remove its stored token.
    Logout {
        /// The account to sign out of. Defaults to the active one.
        #[arg(short, long)]
        user: Option<String>,
    },
    /// Show every account you are signed in to, and which one is active.
    Status,
    /// Switch the active account. With two accounts it toggles; with more it
    /// asks, unless --user names one.
    Switch {
        /// The username to switch to.
        #[arg(short, long)]
        user: Option<String>,
    },
    /// Create a sigit.si account. A confirmation email follows.
    Signup {
        #[arg(long)]
        email: Option<String>,
    },
    /// Send the confirmation email again.
    Resend {
        #[arg(long)]
        email: Option<String>,
    },
    /// Email instructions for choosing a new password.
    ResetPassword {
        #[arg(long)]
        email: Option<String>,
    },
    /// Permanently delete your account.
    DeleteAccount {
        /// Skip the typed confirmation.
        #[arg(short, long)]
        yes: bool,
    },
    /// Let git use your sigit.si sign-in for clones and fetches, by adding a
    /// credential helper to your global git config.
    SetupGit,
    /// Git's credential helper protocol. Git runs this; you don't need to.
    #[command(hide = true)]
    GitCredential {
        #[arg(value_enum)]
        operation: GitCredentialOperation,
    },
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum GitCredentialOperation {
    Get,
    Store,
    Erase,
}

#[derive(clap::Subcommand)]
pub enum RepoCommand {
    /// List your repositories.
    List,
    /// Search all repositories you can see.
    Search {
        /// Case-insensitive substring of the owner or repo name.
        query: Option<String>,
        #[arg(long, default_value_t = 30)]
        limit: u32,
    },
    /// Show a repository's details.
    View {
        /// OWNER/NAME. Defaults to the repo in the current directory.
        repo: Option<String>,
    },
    /// Create a repository, empty unless --readme.
    Create {
        name: String,
        /// Create it under this organization instead of your account.
        #[arg(long)]
        org: Option<String>,
        /// Start it with a README commit.
        #[arg(long)]
        readme: bool,
        #[arg(long)]
        private: bool,
        #[arg(long)]
        description: Option<String>,
        /// Skip the confirmation prompt.
        #[arg(short, long)]
        yes: bool,
    },
    /// Fork a repository into your account or an organization.
    Fork {
        /// OWNER/NAME to fork.
        repo: String,
        /// Fork into this organization instead of your account.
        #[arg(long)]
        org: Option<String>,
        /// Give the fork a different name.
        #[arg(long)]
        name: Option<String>,
        /// Clone the fork once it exists.
        #[arg(long)]
        clone: bool,
    },
    /// Open a repository in your browser.
    Browse { repo: Option<String> },
    /// Clone a repository with git, signing in through `si` so the token
    /// never lands in the URL or on disk.
    Clone {
        /// OWNER/NAME.
        repo: String,
        /// Directory to clone into.
        dir: Option<String>,
        /// Extra arguments for `git clone`, after `--`.
        #[arg(last = true)]
        git_args: Vec<String>,
    },
}

#[derive(clap::Subcommand)]
pub enum PrCommand {
    /// List pull requests in a repository.
    List {
        repo: Option<String>,
        #[arg(long, default_value = "open")]
        state: String,
    },
    /// Show a pull request's details, reviews, comments, and diff.
    View { number: i64, repo: Option<String> },
    /// Print a pull request's unified diff.
    Diff { number: i64, repo: Option<String> },
    /// Open a pull request from one branch into another.
    Create {
        #[arg(long)]
        title: String,
        #[arg(long)]
        head: Option<String>,
        /// The fork holding the head branch, as OWNER/NAME. Defaults to this
        /// checkout's repository when --head is left out and it differs.
        #[arg(long)]
        head_repo: Option<String>,
        /// Branch to merge into. Defaults to main.
        #[arg(long)]
        base: Option<String>,
        /// Stack on this open pull request: its head branch becomes the base.
        /// A pull request can only join a stack when it is opened.
        #[arg(long, value_name = "NUMBER", conflicts_with = "base")]
        stack_on: Option<i64>,
        #[arg(long)]
        body: Option<String>,
        repo: Option<String>,
    },
    /// Merge a pull request into its base branch. This can't be undone.
    Merge {
        number: i64,
        repo: Option<String>,
        /// Squash into one commit instead of adding a merge commit.
        #[arg(long)]
        squash: bool,
        /// Don't ask for confirmation.
        #[arg(long, short)]
        yes: bool,
    },
    /// Show the commit statuses on a pull request's head.
    Checks { number: i64, repo: Option<String> },
    /// Comment on a pull request.
    Comment {
        number: i64,
        #[arg(long)]
        body: String,
        repo: Option<String>,
    },
}

#[derive(clap::Subcommand)]
pub enum IssueCommand {
    /// List issues in a repository.
    List {
        repo: Option<String>,
        #[arg(long, default_value = "open")]
        state: String,
        #[arg(long)]
        query: Option<String>,
    },
    /// Show an issue's details and comments.
    View { number: i64, repo: Option<String> },
    /// Open a new issue.
    Create {
        #[arg(long)]
        title: String,
        #[arg(long)]
        body: Option<String>,
        repo: Option<String>,
    },
    /// Comment on an issue.
    Comment {
        number: i64,
        #[arg(long)]
        body: String,
        repo: Option<String>,
    },
}

#[derive(clap::Subcommand)]
pub enum CodeCommand {
    /// Print a file's contents at a ref.
    View {
        path: String,
        #[arg(long)]
        r#ref: Option<String>,
        repo: Option<String>,
    },
    /// Search a repository's tracked files for a fixed string.
    Search {
        query: String,
        #[arg(long)]
        r#ref: Option<String>,
        #[arg(long, default_value_t = 20)]
        limit: u32,
        repo: Option<String>,
    },
}

#[derive(clap::Subcommand)]
pub enum RunCommand {
    /// List your agent runs, newest first.
    List,
    /// Show a run's status and the end of its transcript.
    View { id: i64 },
    /// Start a run on a GitHub repository where the siGit Code app is
    /// installed and your connected GitHub account can write.
    Start {
        /// OWNER/NAME of the GitHub repository.
        #[arg(long)]
        repo: String,
        /// What the agent should do.
        prompt: String,
    },
    /// Ask a running agent to stop.
    Cancel { id: i64 },
    /// Print the branch, prompt and command for continuing a run on your own
    /// machine.
    Handoff { id: i64 },
}

#[derive(clap::Subcommand)]
pub enum SiteCommand {
    /// Show a repository's site: its address and whether it is live.
    View {
        #[arg(long)]
        repo: Option<String>,
    },
    /// Publish the default branch, or publish it again.
    Publish {
        /// Wait until the site is live or the publish has failed.
        #[arg(long)]
        wait: bool,
        #[arg(long)]
        repo: Option<String>,
    },
    /// Take the site offline.
    Unpublish {
        #[arg(long)]
        repo: Option<String>,
        /// Skip the confirmation prompt.
        #[arg(short, long)]
        yes: bool,
    },
}

#[derive(clap::Subcommand)]
pub enum StatusCommand {
    /// Report a status on a commit.
    Set {
        /// A commit SHA, or a branch, tag or other ref in the current repo.
        sha: String,
        #[arg(long, value_parser = ["pending", "success", "failure", "error"])]
        state: String,
        /// Which check this is, such as ci/test. Defaults to "default".
        #[arg(long)]
        context: Option<String>,
        #[arg(long)]
        description: Option<String>,
        /// Where to see the details, such as a CI run.
        #[arg(long)]
        url: Option<String>,
        #[arg(long)]
        repo: Option<String>,
    },
    /// Show the combined status of a commit and each check behind it.
    View {
        /// A commit SHA or ref. Defaults to HEAD.
        sha: Option<String>,
        #[arg(long)]
        repo: Option<String>,
    },
}

#[derive(clap::Subcommand)]
pub enum HookCommand {
    /// List a repository's webhooks.
    List { repo: Option<String> },
    /// Register a new webhook. Prints the signing secret once — it cannot be
    /// retrieved again.
    Create {
        #[arg(long)]
        url: String,
        #[arg(long, value_delimiter = ',', default_value = "push")]
        events: Vec<String>,
        repo: Option<String>,
    },
    /// Remove a webhook.
    Delete {
        id: i64,
        repo: Option<String>,
        #[arg(short, long)]
        yes: bool,
    },
}

#[derive(clap::Subcommand)]
pub enum SessionCommand {
    /// List your Cloud Sessions.
    List,
    /// Show a session and its transcript.
    View { id: i64 },
    /// Start a new session.
    New {
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        model: Option<String>,
    },
    /// Rename a session or change its model.
    Update {
        id: i64,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        model: Option<String>,
    },
    /// Delete a session.
    Delete {
        id: i64,
        #[arg(short, long)]
        yes: bool,
    },
}

#[derive(clap::Subcommand)]
pub enum BillingCommand {
    /// Show your current plan and cloud usage.
    Show,
    /// Open the hosted checkout to subscribe or change plans.
    Checkout { plan: String },
    /// Open the hosted billing portal.
    Portal,
}

#[derive(clap::Args)]
pub struct BrowseArgs {
    /// What to open: a repo, "OWNER/NAME/pull/N", "OWNER/NAME/issue/N", or
    /// left blank for the current repository.
    pub target: Option<String>,
}

#[derive(clap::Args)]
pub struct McpArgs {
    /// Drop every tool that writes, leaving only the ones that read.
    #[arg(long)]
    pub read_only: bool,

    /// Expose only these tool groups, comma-separated. Defaults to all of
    /// them: account, repo, issue, pr, code, hook, session, billing.
    #[arg(long, value_delimiter = ',', env = "SIGIT_TOOLSETS")]
    pub toolsets: Vec<String>,
}

#[derive(clap::Args)]
pub struct ApiArgs {
    /// Path under /api/v1, e.g. "repos" or "billing".
    pub path: String,
    #[arg(short = 'X', long, default_value = "GET")]
    pub method: String,
    /// Raw JSON request body.
    #[arg(long)]
    pub body: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pr_merge_takes_a_number_and_its_flags() {
        let cli =
            Cli::try_parse_from(["si", "pr", "merge", "4", "acme/demo", "--squash", "-y"]).unwrap();
        assert!(matches!(
            cli.command,
            Command::Pr(PrCommand::Merge {
                number: 4,
                squash: true,
                yes: true,
                repo: Some(ref repo),
            }) if repo == "acme/demo"
        ));
    }
}
