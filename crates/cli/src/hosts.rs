//! The accounts `si` is signed in to, kept in `hosts.json`.
//!
//! Modelled on `gh`'s `hosts.yml`: one entry per host, naming the active
//! account and holding every signed-in account's token. Unlike `gh`, accounts
//! are keyed by the immutable user id. A sigit.si username can change, and a
//! token filed under the old name would be orphaned; the username here is only
//! a label, refreshed whenever the API reports it.

use {
    anyhow::{anyhow, Context, Result},
    serde::{Deserialize, Serialize},
    std::{
        collections::BTreeMap,
        fs,
        path::{Path, PathBuf},
    },
};

const FILE_NAME: &str = "hosts.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    pub username: String,
    pub oauth_token: String,
}

/// The accounts for one host.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostConfig {
    /// The id of the active account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<i64>,
    #[serde(default)]
    pub users: BTreeMap<i64, Account>,
}

/// What `switch` should do when no account is named.
#[derive(Debug, PartialEq, Eq)]
pub enum Next {
    /// Exactly two accounts: the one that is not active.
    Toggle(i64),
    /// More than two: ask.
    Prompt,
}

impl HostConfig {
    pub fn active(&self) -> Option<(i64, &Account)> {
        let id = self.user?;
        self.users.get(&id).map(|account| (id, account))
    }

    /// Add or replace an account, and make it the active one.
    pub fn upsert(&mut self, id: i64, username: &str, token: &str) {
        self.users.insert(
            id,
            Account {
                username: username.to_string(),
                oauth_token: token.trim().to_string(),
            },
        );
        self.user = Some(id);
    }

    pub fn set_active(&mut self, id: i64) -> Result<()> {
        if self.users.contains_key(&id) {
            self.user = Some(id);
            Ok(())
        } else {
            Err(anyhow!("No such account."))
        }
    }

    /// Update an account's username label, e.g. after a rename.
    pub fn relabel(&mut self, id: i64, username: &str) {
        if let Some(account) = self.users.get_mut(&id) {
            account.username = username.to_string();
        }
    }

    /// Remove an account. If it was the active one, the first remaining
    /// account by username takes over. Returns the new active account.
    pub fn remove(&mut self, id: i64) -> Option<i64> {
        self.users.remove(&id);
        if self.user == Some(id) || self.active().is_none() {
            self.user = self
                .users
                .iter()
                .min_by_key(|(_, account)| account.username.to_lowercase())
                .map(|(id, _)| *id);
        }
        self.user
    }

    /// Case-insensitive, like sigit.si usernames.
    pub fn find_by_username(&self, name: &str) -> Option<i64> {
        self.users
            .iter()
            .find(|(_, account)| account.username.eq_ignore_ascii_case(name.trim()))
            .map(|(id, _)| *id)
    }

    pub fn usernames(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.users.values().map(|a| a.username.as_str()).collect();
        names.sort_by_key(|name| name.to_lowercase());
        names
    }

    pub fn next(&self) -> Result<Next> {
        match self.users.len() {
            0 => Err(anyhow!("You are not signed in. Run `si auth login` first.")),
            1 => Err(anyhow!(
                "Only one account is signed in. Run `si auth login` to add another."
            )),
            2 => {
                let active = self.user;
                let other = self.users.keys().find(|id| Some(**id) != active);
                Ok(Next::Toggle(*other.expect("two accounts, one active")))
            }
            _ => Ok(Next::Prompt),
        }
    }
}

/// Every host's accounts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Hosts(pub BTreeMap<String, HostConfig>);

impl Hosts {
    pub fn path(dir: &Path) -> PathBuf {
        dir.join(FILE_NAME)
    }

    /// A missing file is no accounts; an unreadable one is an error rather
    /// than a silent reset, since saving over it would lose every token.
    pub fn load(dir: &Path) -> Result<Self> {
        let path = Self::path(dir);
        match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)
                .with_context(|| format!("{} is not valid JSON.", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e).with_context(|| format!("Could not read {}.", path.display())),
        }
    }

    /// Write atomically, owner-only, dropping hosts left with no accounts.
    pub fn save(&mut self, dir: &Path) -> Result<()> {
        self.0.retain(|_, host| !host.users.is_empty());
        let path = Self::path(dir);
        let tmp = dir.join(format!("{FILE_NAME}.tmp"));
        fs::write(&tmp, serde_json::to_string_pretty(&self.0)?)
            .with_context(|| format!("Could not write {}.", tmp.display()))?;
        restrict_permissions(&tmp)?;
        fs::rename(&tmp, &path).with_context(|| format!("Could not write {}.", path.display()))
    }

    pub fn host(&self, host: &str) -> Option<&HostConfig> {
        self.0.get(host)
    }

    pub fn host_mut(&mut self, host: &str) -> &mut HostConfig {
        self.0.entry(host.to_string()).or_default()
    }
}

#[cfg(unix)]
pub fn restrict_permissions(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;

    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
        .with_context(|| format!("Could not set permissions on {}.", path.display()))
}

#[cfg(not(unix))]
pub fn restrict_permissions(_path: &Path) -> Result<()> {
    // Windows inherits the user-profile ACL, which is already owner-only.
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two() -> HostConfig {
        let mut host = HostConfig::default();
        host.upsert(1, "alice", "ta");
        host.upsert(2, "Bob", "tb");
        host
    }

    #[test]
    fn the_last_account_added_is_active() {
        let host = two();
        assert_eq!(host.active().unwrap().1.username, "Bob");
    }

    #[test]
    fn set_active_switches_the_token() {
        let mut host = two();
        host.set_active(1).unwrap();
        assert_eq!(host.active().unwrap().1.oauth_token, "ta");
        assert!(host.set_active(9).is_err());
    }

    #[test]
    fn a_rename_keeps_the_account_and_replaces_the_token() {
        let mut host = two();
        host.upsert(1, "alice2", "ta2");
        assert_eq!(host.users.len(), 2);
        assert_eq!(host.users[&1].username, "alice2");
        assert_eq!(host.users[&1].oauth_token, "ta2");
        host.relabel(2, "bobby");
        assert_eq!(host.find_by_username("BOBBY"), Some(2));
    }

    #[test]
    fn removing_the_active_account_activates_another() {
        let mut host = two();
        assert_eq!(host.remove(2), Some(1));
        assert_eq!(host.active().unwrap().1.username, "alice");
        assert_eq!(host.remove(1), None);
        assert!(host.user.is_none());
    }

    #[test]
    fn removing_an_inactive_account_keeps_the_active_one() {
        let mut host = two();
        assert_eq!(host.remove(1), Some(2));
    }

    #[test]
    fn usernames_match_case_insensitively() {
        assert_eq!(two().find_by_username("bob"), Some(2));
        assert_eq!(two().find_by_username("nobody"), None);
    }

    #[test]
    fn next_toggles_with_two_and_errors_with_fewer() {
        let mut host = two();
        assert_eq!(host.next().unwrap(), Next::Toggle(1));
        host.set_active(1).unwrap();
        assert_eq!(host.next().unwrap(), Next::Toggle(2));
        assert!(HostConfig::default().next().is_err());
        host.remove(2);
        assert!(host.next().is_err());
        host.upsert(2, "bob", "tb");
        host.upsert(3, "carol", "tc");
        assert_eq!(host.next().unwrap(), Next::Prompt);
    }

    #[test]
    fn hosts_stay_separate_and_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let mut hosts = Hosts::default();
        hosts.host_mut("sigit.si").upsert(1, "alice", "ta");
        hosts.host_mut("localhost:3000").upsert(1, "dev", "td");
        hosts.save(dir.path()).unwrap();

        let loaded = Hosts::load(dir.path()).unwrap();
        assert_eq!(loaded.host("sigit.si").unwrap().users[&1].oauth_token, "ta");
        assert_eq!(
            loaded.host("localhost:3000").unwrap().users[&1].oauth_token,
            "td"
        );
    }

    #[test]
    fn a_missing_file_is_empty_and_a_broken_one_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        assert!(Hosts::load(dir.path()).unwrap().0.is_empty());
        fs::write(Hosts::path(dir.path()), "{nope").unwrap();
        assert!(Hosts::load(dir.path()).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn the_saved_file_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let mut hosts = Hosts::default();
        hosts.host_mut("sigit.si").upsert(1, "alice", "ta");
        hosts.save(dir.path()).unwrap();
        let mode = fs::metadata(Hosts::path(dir.path()))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}
