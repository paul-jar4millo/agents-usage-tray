//! Antigravity limits from the official CLI: `agy usage`. `agy` keeps its own
//! session fresh, so the app reads no Antigravity credential. The fields of
//! its JSON are not documented, so a change of shape is an error.

use super::{FIVE_HOURS, Kind, Limit, Reading, WEEK, command, output, timestamp};
use crate::config::Config;
use chrono::Utc;
use serde_json::Value;
use std::path::PathBuf;

/// `agy` starts every MCP server in `~/.gemini/config/mcp_config.json` even to
/// answer about usage, and has no flag to skip them; a server that gets its
/// own console also flashes a terminal window. A home folder of the app's own
/// has no MCP servers, and the sign-in still works because `agy` keeps it in
/// the Windows Credential Manager.
fn isolated_home() -> Result<PathBuf, String> {
    let home = crate::config::data_dir().join("agy-home");
    std::fs::create_dir_all(&home).map_err(|e| e.to_string())?;
    Ok(home)
}

pub fn fetch(config: &Config) -> Result<Reading, String> {
    let mut process = command(config, Kind::Antigravity)?;
    process
        .args(["usage", "--json"])
        .env("USERPROFILE", isolated_home()?)
        // The updater runs detached and its `agy --version` opens a console
        // window. The user's own `agy` keeps the shared binary up to date.
        .env("AGY_CLI_DISABLE_AUTO_UPDATE", "true");
    let limits = parse(&output(process, "agy")?)
        .ok_or("No limits reported. Update agy, or sign in from Settings")?;
    Ok(Reading {
        limits,
        at: Utc::now().timestamp(),
    })
}

fn parse(output: &str) -> Option<Vec<Limit>> {
    let reply: Value = serde_json::from_str(output.trim()).ok()?;
    let list = |value: &Value| value.as_array().cloned().unwrap_or_default();
    let mut limits = Vec::new();
    for group in list(&reply["command"]["data"]["groups"]) {
        let name = group["name"].as_str().unwrap_or("Models");
        let name = name
            .trim_end_matches(" models")
            .trim_end_matches(" Models")
            .replace(" and ", "/");
        let first = limits.len();
        for bucket in list(&group["buckets"]) {
            let Some(remaining) = bucket["remaining_fraction"].as_f64() else {
                continue;
            };
            let (label, window) = match bucket["window"].as_str() {
                Some("5h") => ("5 h", Some(FIVE_HOURS)),
                Some("weekly") => ("Week", Some(WEEK)),
                _ => (bucket["name"].as_str().unwrap_or("Limit"), None),
            };
            limits.push(Limit {
                label: format!("{name} · {label}"),
                used: (1.0 - remaining.clamp(0.0, 1.0)) * 100.0,
                // An untouched window reports the Unix epoch: no reset yet.
                resets_at: bucket["reset_time"]
                    .as_str()
                    .and_then(timestamp)
                    .filter(|at| *at > 0),
                window,
            });
        }
        // Shorter windows first within each group.
        limits[first..].sort_by_key(|l| l.window);
    }
    (!limits.is_empty()).then_some(limits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn usage_reply_becomes_limits_and_epoch_means_no_reset() {
        let reply = json!({"status": "SUCCESS", "command": {"name": "usage", "data": {"groups": [
            {"name": "Gemini Models", "buckets": [
                {"id": "g-w", "window": "weekly", "remaining_fraction": 0.75, "reset_time": "2026-12-03T17:01:09Z"},
                {"id": "g-5h", "window": "5h", "remaining_fraction": 0.5, "reset_time": "2026-11-26T22:01:09Z"}
            ]},
            {"name": "Claude and GPT models", "buckets": [
                {"id": "3p-5h", "window": "5h", "remaining_fraction": 1, "reset_time": "1970-01-01T00:00:00Z"}
            ]}
        ]}}});
        let limits = parse(&reply.to_string()).expect("limits");
        let labels: Vec<_> = limits.iter().map(|l| l.label.as_str()).collect();
        assert_eq!(
            labels,
            ["Gemini · 5 h", "Gemini · Week", "Claude/GPT · 5 h"]
        );
        assert_eq!(limits[0].used, 50.0);
        assert!(limits[0].resets_at.is_some());
        assert_eq!(limits[2].resets_at, None);
    }

    #[test]
    fn a_reply_without_limits_is_not_a_reading() {
        assert_eq!(parse(r#"{"status":"ERROR"}"#), None);
        assert_eq!(parse("authentication required"), None);
    }
}
