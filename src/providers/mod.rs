//! Plan limits per account, always asked to the official CLIs. A new kind of
//! provider needs one module, one `Kind` and its arms below.

pub mod antigravity;
pub mod claude;
mod run;

use crate::config::Config;
use chrono::DateTime;
use run::{command, output};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const FIVE_HOURS: i64 = 5 * 3600;
pub const WEEK: i64 = 7 * 24 * 3600;
/// Seconds between automatic requests; every one of them starts a CLI.
pub const EVERY: i64 = 600;

/// One plan limit, as a percentage already used.
#[derive(Debug, Clone, PartialEq)]
pub struct Limit {
    pub label: String,
    pub used: f64,
    pub resets_at: Option<i64>,
    /// Length of the window that ends at `resets_at`.
    pub window: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub limits: Vec<Limit>,
    pub at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Claude,
    Antigravity,
}

impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Claude, Kind::Antigravity];

    /// The product whose CLI is asked, and the command that starts it.
    pub fn cli_name(self) -> (&'static str, &'static str) {
        match self {
            Kind::Claude => ("Claude Code", "claude"),
            Kind::Antigravity => ("Antigravity", "agy"),
        }
    }

    /// The CLI in the folder its installer uses, or else in `PATH`.
    pub fn find(self) -> Option<PathBuf> {
        let usual = match self {
            Kind::Claude => env_dir("USERPROFILE").join(".local/bin/claude.exe"),
            Kind::Antigravity => env_dir("LOCALAPPDATA").join("agy/bin/agy.exe"),
        };
        if usual.is_file() {
            return Some(usual);
        }
        let command = self.cli_name().1;
        std::env::split_paths(&std::env::var_os("PATH")?)
            // npm installs a `.cmd`.
            .flat_map(|folder| ["exe", "cmd"].map(|e| folder.join(command).with_extension(e)))
            .find(|file| file.is_file())
    }
}

/// Disc colours for the tray icons. White text passes 4.5:1 on all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Blue,
    Gold,
    Teal,
    Violet,
    Rose,
    Green,
}

impl Color {
    pub const ALL: [Color; 6] = [
        Color::Blue,
        Color::Gold,
        Color::Teal,
        Color::Violet,
        Color::Rose,
        Color::Green,
    ];

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Color::Blue => [27, 72, 181],
            Color::Gold => [138, 97, 0],
            Color::Teal => [0, 110, 126],
            Color::Violet => [110, 64, 170],
            Color::Rose => [172, 38, 88],
            Color::Green => [46, 112, 52],
        }
    }
}

/// One tracked account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Provider {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    pub letter: char,
    pub color: Color,
    #[serde(default = "yes")]
    pub enabled: bool,
    /// Claude Code only: the folder of an account other than `~/.claude`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_dir: Option<PathBuf>,
}

fn yes() -> bool {
    true
}

/// The character for a tray icon: the first one that can be drawn.
pub fn icon_letter(text: &str) -> Option<char> {
    text.chars()
        .find(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
}

impl Provider {
    /// A Claude Code account. `folder` is `None` for the usual `~/.claude`;
    /// `.claude-work` becomes "Claude Work" with the letter W.
    pub fn claude(folder: Option<PathBuf>) -> Self {
        let id = folder
            .as_deref()
            .and_then(Path::file_name)
            .map_or("claude".into(), |name| {
                name.to_string_lossy().to_lowercase()
            });
        let id = id.trim_start_matches('.').to_string();
        let suffix = id.strip_prefix("claude").unwrap_or(&id);
        let words: Vec<String> = suffix
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(|word| {
                let mut letters = word.chars();
                let first = letters.next().into_iter().flat_map(char::to_uppercase);
                first.collect::<String>() + letters.as_str()
            })
            .collect();
        let suffix = words.join(" ");
        Self {
            kind: Kind::Claude,
            name: format!("Claude {suffix}").trim_end().into(),
            letter: icon_letter(&suffix).unwrap_or('C'),
            color: Color::Blue,
            enabled: true,
            config_dir: folder,
            id,
        }
    }

    pub fn antigravity() -> Self {
        Self {
            id: "antigravity".into(),
            kind: Kind::Antigravity,
            name: "Antigravity".into(),
            letter: 'A',
            color: Color::Teal,
            enabled: true,
            config_dir: None,
        }
    }

    /// Changes the letter and the colour if another account has them.
    pub fn stand_out(&mut self, others: &[Provider]) {
        let taken = |letter: char| others.iter().any(|o| o.letter == letter);
        if taken(self.letter) {
            let free = self
                .name
                .chars()
                .chain('1'..='9')
                .filter_map(|c| icon_letter(&c.to_string()))
                .find(|c| !taken(*c));
            self.letter = free.unwrap_or(self.letter);
        }
        let used = |color: Color| others.iter().any(|o| o.color == color);
        if used(self.color) {
            let free = Color::ALL.into_iter().find(|c| !used(*c));
            self.color = free.unwrap_or(self.color);
        }
    }

    pub fn fetch(&self, config: &Config) -> Result<Reading, String> {
        match self.kind {
            Kind::Claude => claude::fetch(config, self),
            Kind::Antigravity => antigravity::fetch(config),
        }
    }

    /// Who is signed in, when the CLI can tell.
    pub fn account(&self, config: &Config) -> Option<String> {
        match self.kind {
            Kind::Claude => claude::account(config, self),
            Kind::Antigravity => None,
        }
    }

    /// Runs the CLI's own sign-in in a console and waits until it closes.
    pub fn sign_in(&self, config: &Config) -> Result<(), String> {
        let mut command = command(config, self.kind)?;
        match self.kind {
            Kind::Claude => {
                claude::use_account(&mut command, self);
                command.args(["auth", "login"])
            }
            Kind::Antigravity => command.arg("login"),
        };
        run::in_console(command).map_err(|e| format!("Could not open the sign-in: {e}"))
    }
}

/// Accounts of the installed CLIs. A Claude Code account is a `~/.claude*`
/// folder with a credentials file, which is never opened.
pub fn detect(config: &Config) -> Vec<Provider> {
    let mut found = Vec::new();
    if config.program(Kind::Claude).is_some() {
        let mut folders: Vec<PathBuf> = std::fs::read_dir(env_dir("USERPROFILE"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| is_claude_account(path))
            .collect();
        folders.sort();
        found.extend(folders.into_iter().map(|path| {
            let usual = path.file_name().is_some_and(|name| name == ".claude");
            Provider::claude((!usual).then_some(path))
        }));
    }
    if config.program(Kind::Antigravity).is_some() {
        found.push(Provider::antigravity());
    }
    found
}

fn is_claude_account(path: &Path) -> bool {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    (name == ".claude" || name.starts_with(".claude-")) && path.join(".credentials.json").is_file()
}

pub fn timestamp(text: &str) -> Option<i64> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|t| t.timestamp())
}

pub fn env_dir(name: &str) -> PathBuf {
    std::env::var_os(name)
        .map(PathBuf::from)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_names_the_account() {
        let job = Provider::claude(Some("C:/u/.claude-side-job".into()));
        assert_eq!(job.id, "claude-side-job");
        assert_eq!((job.name.as_str(), job.letter), ("Claude Side Job", 'S'));
        assert_eq!(Provider::claude(None).name, "Claude");
    }
}
