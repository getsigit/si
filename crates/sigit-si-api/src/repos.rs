//! Repositories and their webhooks.

use crate::{
    client::Client,
    error::Result,
    models::{GitCredential, Hook, Repository},
};

/// Fields accepted by `POST /api/v1/repos`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct NewRepository {
    pub name: String,
    pub is_private: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// An organization to create it under; the signed-in user when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Seed a first commit with a README instead of an empty repository.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub readme: bool,
}

/// Fields accepted by `POST /api/v1/repos/:owner/:repo/forks`.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct NewFork {
    /// An organization to fork into; the signed-in user when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The fork's name; the source's when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl NewFork {
    /// Blank values count as absent, as they do for [`NewRepository`].
    pub fn new(owner: Option<String>, name: Option<String>) -> Self {
        let present = |value: Option<String>| value.filter(|v| !v.trim().is_empty());
        Self {
            owner: present(owner),
            name: present(name),
        }
    }
}

impl NewRepository {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            is_private: false,
            description: None,
            owner: None,
            readme: false,
        }
    }

    pub fn owner(mut self, owner: Option<String>) -> Self {
        self.owner = owner.filter(|o| !o.trim().is_empty());
        self
    }

    pub fn readme(mut self, readme: bool) -> Self {
        self.readme = readme;
        self
    }

    pub fn private(mut self, private: bool) -> Self {
        self.is_private = private;
        self
    }

    pub fn description(mut self, description: Option<String>) -> Self {
        self.description = description.filter(|d| !d.trim().is_empty());
        self
    }
}

impl Client {
    /// `GET /api/v1/repos` — the signed-in user's repositories, newest first.
    pub async fn repos(&self) -> Result<Vec<Repository>> {
        self.get("repos").await
    }

    /// `POST /api/v1/repos` — creates a repository, empty unless `readme`.
    pub async fn create_repo(&self, repo: &NewRepository) -> Result<Repository> {
        self.post("repos", repo).await
    }

    /// `POST /api/v1/repos/:owner/:repo/forks`
    pub async fn fork_repo(&self, owner: &str, repo: &str, fork: &NewFork) -> Result<Repository> {
        self.post(&format!("repos/{owner}/{repo}/forks"), fork)
            .await
    }

    /// `GET /api/v1/repos/:owner/:repo/hooks`
    pub async fn hooks(&self, owner: &str, repo: &str) -> Result<Vec<Hook>> {
        self.get(&format!("repos/{owner}/{repo}/hooks")).await
    }

    /// `POST /api/v1/repos/:owner/:repo/hooks`
    ///
    /// The response is the only place the signing secret ever appears.
    pub async fn create_hook(
        &self,
        owner: &str,
        repo: &str,
        url: &str,
        events: &[String],
    ) -> Result<Hook> {
        let body = serde_json::json!({ "url": url, "events": events });
        self.post(&format!("repos/{owner}/{repo}/hooks"), &body)
            .await
    }

    /// `DELETE /api/v1/repos/:owner/:repo/hooks/:id`
    pub async fn delete_hook(&self, owner: &str, repo: &str, id: i64) -> Result<()> {
        self.delete(&format!("repos/{owner}/{repo}/hooks/{id}"))
            .await
    }

    /// `POST /api/v1/git_credentials` — mints a 1-hour, read-scoped git
    /// password. This, not the account token, is what git clones with.
    pub async fn git_credential(&self) -> Result<GitCredential> {
        self.post("git_credentials", &serde_json::json!({})).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_and_readme_are_sent_only_when_asked_for() {
        let plain = serde_json::to_value(NewRepository::new("demo")).unwrap();
        assert!(plain.get("owner").is_none());
        assert!(plain.get("readme").is_none());

        let org = NewRepository::new("demo")
            .owner(Some("acme".into()))
            .readme(true);
        let json = serde_json::to_value(&org).unwrap();
        assert_eq!(json["owner"], "acme");
        assert_eq!(json["readme"], true);
    }

    #[test]
    fn a_blank_fork_owner_or_name_is_left_out() {
        let fork = NewFork::new(Some("  ".into()), Some(String::new()));
        assert_eq!(serde_json::to_value(&fork).unwrap(), serde_json::json!({}));
    }

    #[test]
    fn a_blank_description_is_omitted_rather_than_sent_as_empty() {
        let repo = NewRepository::new("demo").description(Some("   ".into()));
        let json = serde_json::to_value(&repo).unwrap();
        assert!(json.get("description").is_none());
    }

    #[test]
    fn a_real_description_is_sent() {
        let repo = NewRepository::new("demo")
            .private(true)
            .description(Some("A demo repo".into()));
        let json = serde_json::to_value(&repo).unwrap();
        assert_eq!(json["description"], "A demo repo");
        assert_eq!(json["is_private"], true);
    }
}
