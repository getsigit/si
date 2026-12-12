//! Pull requests. Served by the MCP tools; see [`crate::mcp`] for why.

use {
    crate::{
        client::Client,
        error::Result,
        issues::State,
        models::{CreatedRef, PullRequest, PullRequestSummary},
    },
    serde_json::{json, Value},
};

/// What a new pull request targets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PullBase<'a> {
    /// A branch to merge into.
    Branch(&'a str),
    /// An open pull request to stack on. The server uses its head branch as
    /// the base and puts both in one stack.
    PullRequest(i64),
}

impl PullBase<'_> {
    fn insert(self, args: &mut Value) {
        match self {
            Self::Branch(branch) => args["base"] = branch.into(),
            Self::PullRequest(number) => args["base_pull_request"] = number.into(),
        }
    }
}

impl Client {
    /// Pull requests in `owner/repo`.
    pub async fn pulls(&self, repo: &str, state: State) -> Result<Vec<PullRequestSummary>> {
        let args = json!({ "repo": repo, "state": state.as_str() });
        self.call_tool_as("list_pull_requests", args).await
    }

    /// One pull request with its comments, reviews and unified diff. The server
    /// truncates diffs past 100 kB and flags it on the result.
    pub async fn pull(&self, repo: &str, number: i64) -> Result<PullRequest> {
        self.call_tool_as(
            "get_pull_request",
            json!({ "repo": repo, "number": number }),
        )
        .await
    }

    /// Open a pull request from `head` into `base`. `head_repo` names the fork
    /// that holds `head`, when it isn't `repo` itself.
    pub async fn create_pull(
        &self,
        repo: &str,
        title: &str,
        head: &str,
        base: PullBase<'_>,
        body: Option<&str>,
        head_repo: Option<&str>,
    ) -> Result<CreatedRef> {
        let mut args = json!({
            "repo": repo,
            "title": title,
            "head": head,
        });
        base.insert(&mut args);
        if let Some(body) = body {
            args["body"] = body.into();
        }
        if let Some(head_repo) = head_repo {
            args["head_repo"] = head_repo.into();
        }
        self.call_tool_as("create_pull_request", args).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stacked_pull_request_sends_no_base_branch() {
        let mut branch = json!({});
        PullBase::Branch("main").insert(&mut branch);
        assert_eq!(branch, json!({ "base": "main" }));

        let mut stacked = json!({});
        PullBase::PullRequest(4).insert(&mut stacked);
        assert_eq!(stacked, json!({ "base_pull_request": 4 }));
    }
}
