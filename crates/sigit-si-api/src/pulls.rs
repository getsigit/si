//! Pull requests. Reading and opening them goes through the MCP tools (see
//! [`crate::mcp`] for why); merging is plain REST.

use {
    crate::{
        client::Client,
        error::Result,
        issues::State,
        models::{CreatedRef, MergedPull, PullRequest, PullRequestSummary},
    },
    reqwest::{Method, RequestBuilder},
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

/// How a pull request's head lands on its base.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MergeMethod {
    /// A merge commit.
    #[default]
    Merge,
    /// One commit on the base branch.
    Squash,
}

impl MergeMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Merge => "merge",
            Self::Squash => "squash",
        }
    }
}

impl Client {
    /// `POST /api/v1/repos/:owner/:repo/pulls/:number/merge`
    ///
    /// A refusal lists every unmet requirement (draft, conflicts, reviews,
    /// checks, a pull request below it in a stack) in the error message.
    pub async fn merge_pull(
        &self,
        owner: &str,
        repo: &str,
        number: i64,
        method: MergeMethod,
    ) -> Result<MergedPull> {
        self.send(self.merge_pull_request(owner, repo, number, method))
            .await
    }

    fn merge_pull_request(
        &self,
        owner: &str,
        repo: &str,
        number: i64,
        method: MergeMethod,
    ) -> RequestBuilder {
        self.request(
            Method::POST,
            &format!("repos/{owner}/{repo}/pulls/{number}/merge"),
        )
        .json(&json!({ "merge_method": method.as_str() }))
    }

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
    use {super::*, crate::Environment};

    #[test]
    fn a_merge_is_posted_to_the_pull_request() {
        let client = Client::builder(Environment::Production)
            .base_url("https://sigit.si")
            .token("tok")
            .build()
            .unwrap();
        let request = client
            .merge_pull_request("seto", "demo", 4, MergeMethod::Squash)
            .build()
            .unwrap();

        assert_eq!(request.method(), Method::POST);
        assert_eq!(
            request.url().as_str(),
            "https://sigit.si/api/v1/repos/seto/demo/pulls/4/merge"
        );
        let body = request.body().and_then(|b| b.as_bytes()).unwrap();
        let body: Value = serde_json::from_slice(body).unwrap();
        assert_eq!(body, json!({ "merge_method": "squash" }));
    }

    #[test]
    fn a_merged_pull_request_parses() {
        let body = r#"{"number":4,"state":"merged","merged":true,"merge_commit_sha":"abc",
            "merge_method":"merge","base":"main","url":"https://sigit.si/seto/demo/pull/4"}"#;
        let merged: MergedPull = serde_json::from_str(body).unwrap();
        assert_eq!(merged.merge_commit_sha, "abc");
        assert_eq!(merged.base, "main");
    }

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
