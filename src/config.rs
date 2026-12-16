//! Where the app keeps its files, and the settings the panel edits in
//! `%APPDATA%\agents-usage-tray\config.json`.

use crate::providers::{self, Kind, Provider};
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Names the executable, its data folder, its single-instance mutex and its
/// "Start with Windows" entry. The installer uses the same name.
pub const APP_ID: &str = "agents-usage-tray";

/// `%APPDATA%\agents-usage-tray`: settings and the CLIs' working folders.
pub fn data_dir() -> PathBuf {
    providers::env_dir("APPDATA").join(APP_ID)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Config {
    /// The tracked accounts, in display order. Detected when empty.
    pub providers: Vec<Provider>,
    /// Only needed when the CLI is neither in its usual folder nor in `PATH`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub claude_path: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agy_path: Option<PathBuf>,
}

impl Config {
    /// Reads the settings and, on the first run, fills them with the accounts
    /// found on this PC. The second value is a problem to show to the user.
    pub fn load() -> (Self, Option<String>) {
        let file = data_dir().join("config.json");
        let (mut config, error) = Self::read(&file);
        if config.providers.is_empty() {
            for provider in providers::detect(&config) {
                config.add(provider);
            }
            // After an error the file may still hold the user's settings.
            if error.is_none() && !config.providers.is_empty() {
                let saved = config.save();
                return (config, saved.err());
            }
        }
        (config, error)
    }

    fn read(file: &Path) -> (Self, Option<String>) {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return (Self::default(), None),
            Err(e) => {
                let text = format!("Could not read the settings, so these are the defaults: {e}");
                return (Self::default(), Some(text));
            }
        };
        match serde_json::from_str(text.trim_start_matches('\u{feff}')) {
            Ok(config) => (config, None),
            Err(error) => {
                // Kept aside, because the next save replaces `config.json`.
                let _ = std::fs::rename(file, file.with_file_name("config.invalid.json"));
                let text = format!("Invalid settings, moved to config.invalid.json: {error}");
                (Self::default(), Some(text))
            }
        }
    }

    /// Adds an account with a letter and a colour of its own. Returns false
    /// when it is already there.
    pub fn add(&mut self, mut provider: Provider) -> bool {
        if self.providers.iter().any(|p| p.id == provider.id) {
            return false;
        }
        provider.stand_out(&self.providers);
        self.providers.push(provider);
        true
    }

    /// Accounts found on this PC that are not tracked yet.
    pub fn untracked(&self) -> Vec<Provider> {
        let mut found = providers::detect(self);
        found.retain(|f| self.providers.iter().all(|p| p.id != f.id));
        found
    }

    pub fn program(&self, kind: Kind) -> Option<PathBuf> {
        let chosen = match kind {
            Kind::Claude => &self.claude_path,
            Kind::Antigravity => &self.agy_path,
        };
        chosen.clone().or_else(|| kind.find())
    }

    /// Writes to a second file first, so a crash cannot leave half a file.
    pub fn save(&self) -> Result<(), String> {
        let write = || -> std::io::Result<()> {
            let folder = data_dir();
            std::fs::create_dir_all(&folder)?;
            let draft = folder.join("config.json.tmp");
            std::fs::write(&draft, serde_json::to_string_pretty(self)?)?;
            std::fs::rename(draft, folder.join("config.json"))
        };
        write().map_err(|e| format!("Could not save the settings: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_accounts_read_back_the_same() {
        let mut config = Config::default();
        config.add(Provider::claude(Some("D:/.claude-job".into())));
        config.add(Provider::antigravity());
        config.providers[1].enabled = false;
        let text = serde_json::to_string(&config).unwrap();
        let again: Config = serde_json::from_str(&text).unwrap();
        assert_eq!(again.providers, config.providers);
    }

    #[test]
    fn the_same_account_is_added_once_and_each_one_stands_out() {
        let mut config = Config::default();
        assert!(config.add(Provider::claude(None)));
        assert!(!config.add(Provider::claude(None)));
        assert!(config.add(Provider::claude(Some("C:/x/.claude-c".into()))));
        let [a, b] = &config.providers[..] else {
            panic!("expected two accounts");
        };
        assert_ne!(a.letter, b.letter);
        assert_ne!(a.color, b.color);
    }

    #[test]
    fn only_a_missing_file_counts_as_a_first_run() {
        let folder = std::env::temp_dir().join(format!("{APP_ID}-test-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join("config.json");
        assert_eq!(Config::read(&file).1, None);
        // A folder in its place stands for a file that cannot be read.
        assert!(Config::read(&folder).1.is_some());
        std::fs::write(&file, "{ broken").unwrap();
        assert!(Config::read(&file).1.is_some());
        assert!(folder.join("config.invalid.json").is_file());
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
