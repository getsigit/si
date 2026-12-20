//! Where `si` keeps its credentials.
//!
//! One directory per environment under `$HOME`: `~/.sigit` for production,
//! `~/.sigit-dev` for a local server. Accounts live in `hosts.json` there (see
//! [`crate::hosts`]); a bare `token` file from before multi-account support is
//! still read until the next command that can migrate it. `SIGIT_TOKEN`
//! overrides everything, which is how CI authenticates without a login step.

use {
    crate::hosts::Hosts,
    anyhow::{anyhow, Context, Result},
    sigit_si_api::Environment,
    std::{
        fs,
        path::{Path, PathBuf},
    },
};

/// Environment variable holding a token, checked before any stored account.
pub const TOKEN_ENV: &str = "SIGIT_TOKEN";

/// `~/.sigit` (or `~/.sigit-dev`), created if absent.
pub fn config_dir(environment: Environment) -> Result<PathBuf> {
    let home = dirs::home_dir().ok_or_else(|| anyhow!("Could not locate your home directory."))?;
    let dir = home.join(environment.config_dir_name());
    fs::create_dir_all(&dir).with_context(|| format!("Could not create {}.", dir.display()))?;
    Ok(dir)
}

/// The key accounts are filed under: the host of the environment's base URL,
/// such as `sigit.si` or `localhost:3000`. It follows `SIGIT_HOST`, so a
/// staging box has accounts of its own.
pub fn host_key(environment: Environment) -> String {
    host_of(&environment.base_url())
}

fn host_of(base_url: &str) -> String {
    base_url
        .split_once("://")
        .map_or(base_url, |(_, rest)| rest)
        .trim_end_matches('/')
        .to_string()
}

fn legacy_path(dir: &Path) -> PathBuf {
    dir.join("token")
}

/// The pre-multi-account token file, if it holds anything.
pub fn legacy_token(environment: Environment) -> Option<String> {
    let dir = config_dir(environment).ok()?;
    let token = fs::read_to_string(legacy_path(&dir))
        .ok()?
        .trim()
        .to_string();
    (!token.is_empty()).then_some(token)
}

/// Write the legacy token file, owner-only. Only a sign-in whose account
/// could not be looked up uses it; the next `si auth` command migrates it.
pub fn write_legacy_token(environment: Environment, token: &str) -> Result<PathBuf> {
    let path = legacy_path(&config_dir(environment)?);
    fs::write(&path, token.trim())
        .with_context(|| format!("Could not write {}.", path.display()))?;
    crate::hosts::restrict_permissions(&path)?;
    Ok(path)
}

pub fn clear_legacy_token(environment: Environment) -> Result<()> {
    let path = legacy_path(&config_dir(environment)?);
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e).with_context(|| format!("Could not remove {}.", path.display())),
    }
}

/// The token to use: `SIGIT_TOKEN`, else the active account's, else the legacy
/// file.
///
/// Returns `None` rather than an error when there is simply no token — "not
/// signed in" is an expected state that callers phrase themselves.
pub fn read_token(environment: Environment) -> Option<String> {
    if let Some(token) = env_token() {
        return Some(token);
    }
    let dir = config_dir(environment).ok()?;
    resolve_token(&dir, &host_key(environment)).or_else(|| legacy_token(environment))
}

/// The token from `SIGIT_TOKEN`, if set and non-empty.
pub fn env_token() -> Option<String> {
    let token = std::env::var(TOKEN_ENV).ok()?.trim().to_string();
    (!token.is_empty()).then_some(token)
}

fn resolve_token(dir: &Path, host: &str) -> Option<String> {
    let hosts = Hosts::load(dir).ok()?;
    let (_, account) = hosts.host(host)?.active()?;
    Some(account.oauth_token.clone())
}

/// Load the accounts for this environment, with the directory they came from.
pub fn load_hosts(environment: Environment) -> Result<(PathBuf, Hosts)> {
    let dir = config_dir(environment)?;
    let hosts = Hosts::load(&dir)?;
    Ok((dir, hosts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_environment_gets_its_own_directory() {
        assert_ne!(
            Environment::Dev.config_dir_name(),
            Environment::Production.config_dir_name()
        );
    }

    #[test]
    fn the_host_key_drops_the_scheme() {
        assert_eq!(host_of("https://sigit.si"), "sigit.si");
        assert_eq!(host_of("http://localhost:3000/"), "localhost:3000");
    }

    #[test]
    fn the_active_account_supplies_the_token() {
        let dir = tempfile::tempdir().unwrap();
        let mut hosts = Hosts::default();
        hosts.host_mut("sigit.si").upsert(1, "alice", "ta");
        hosts.host_mut("sigit.si").upsert(2, "bob", "tb");
        hosts.host_mut("sigit.si").set_active(1).unwrap();
        hosts.save(dir.path()).unwrap();

        assert_eq!(resolve_token(dir.path(), "sigit.si").as_deref(), Some("ta"));
        assert_eq!(resolve_token(dir.path(), "other.example"), None);
    }
}
