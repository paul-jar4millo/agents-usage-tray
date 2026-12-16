//! Claude limits from the official CLI: `claude -p /usage`. The CLI answers the
//! command itself without starting a model turn and uses its own session, so
//! the app reads no Claude credential. The structured `usage_report` in the
//! `stream-json` output is not documented, so a change of shape is an error.

use super::{FIVE_HOURS, Kind, Limit, Provider, Reading, WEEK, command, output, timestamp};
use crate::config::Config;
use chrono::Utc;
use serde_json::Value;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

/// Safe mode skips the user's hooks, plugins and MCP servers, which would
/// otherwise start on every request.
const ARGS: [&str; 8] = [
    "-p",
    "/usage",
    "--output-format",
    "stream-json",
    "--verbose",
    "--no-session-persistence",
    "--safe-mode",
    "--strict-mcp-config",
];

/// Set when `claude` did not treat `/usage` as a command. Asking again could
/// send it to a model as a prompt and spend quota, so the app stops asking.
static UNSUPPORTED: AtomicBool = AtomicBool::new(false);

const UNSUPPORTED_TEXT: &str =
    "This claude version did not run /usage as a command: update it and restart the app";

/// Without the variable, `claude` uses the account in `~/.claude`.
pub fn use_account(command: &mut Command, provider: &Provider) {
    if let Some(folder) = &provider.config_dir {
        command.env("CLAUDE_CONFIG_DIR", folder);
    }
}

pub fn fetch(config: &Config, provider: &Provider) -> Result<Reading, String> {
    if UNSUPPORTED.load(Ordering::Relaxed) {
        return Err(UNSUPPORTED_TEXT.into());
    }
    let mut process = command(config, Kind::Claude)?;
    process.args(ARGS);
    use_account(&mut process, provider);
    match parse(&output(process, "claude")?) {
        Reply::Limits(limits) => Ok(Reading {
            limits,
            at: Utc::now().timestamp(),
        }),
        Reply::NotACommand => {
            UNSUPPORTED.store(true, Ordering::Relaxed);
            Err(UNSUPPORTED_TEXT.into())
        }
        Reply::NoReport => Err("No limits reported. Sign in from Settings".into()),
        Reply::Failed => Err("claude failed. Sign in from Settings".into()),
    }
}

/// Plan and email of the account, from `claude auth status`.
pub fn account(config: &Config, provider: &Provider) -> Option<String> {
    let mut process = command(config, Kind::Claude).ok()?;
    process.args(["auth", "status"]);
    use_account(&mut process, provider);
    parse_account(&output(process, "claude").ok()?)
}

fn parse_account(text: &str) -> Option<String> {
    let status: Value = serde_json::from_str(text).ok()?;
    if status["loggedIn"] == false {
        return Some("Signed out".into());
    }
    let plan = status["subscriptionType"].as_str().map(|plan| {
        let (first, rest) = plan.split_at_checked(1).unwrap_or((plan, ""));
        first.to_uppercase() + rest
    });
    let parts: Vec<String> = plan
        .into_iter()
        .chain(status["email"].as_str().map(Into::into))
        .filter(|part| !part.is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

#[derive(Debug, PartialEq)]
pub enum Reply {
    Limits(Vec<Limit>),
    /// The command ran but reported no limits, as when signed out.
    NoReport,
    /// The output has no usable result.
    Failed,
    /// The CLI answered without running the `usage` command.
    NotACommand,
}

/// One entry of `usage_report.rate_limits.limits`.
fn limit(value: &Value) -> Option<Limit> {
    let kind = value["kind"].as_str()?;
    let (label, window) = match (value["group"].as_str()?, kind) {
        ("session", "session") => ("5 h".to_string(), FIVE_HOURS),
        ("weekly", "weekly_all") => ("Week".to_string(), WEEK),
        ("weekly", other) => {
            let scope = &value["scope"];
            let name = scope["model"]["display_name"]
                .as_str()
                .or_else(|| scope.as_str())
                .unwrap_or_else(|| other.trim_start_matches("weekly_"));
            (format!("Week {name}"), WEEK)
        }
        _ => return None,
    };
    Some(Limit {
        label,
        used: value["percent"].as_f64()?,
        resets_at: value["resets_at"].as_str().and_then(timestamp),
        window: Some(window),
    })
}

/// Reads the `stream-json` lines. Nothing else in them is kept or logged.
pub fn parse(output: &str) -> Reply {
    let mut limits = Vec::new();
    let mut result = None;
    for line in output.lines() {
        let Ok(event) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if event["type"] == "result" {
            result = Some(event);
        } else if let Some(found) = event["usage_report"]["rate_limits"]["limits"].as_array() {
            limits = found.iter().filter_map(limit).collect();
        }
    }
    let Some(result) = result else {
        return Reply::Failed;
    };
    if result["local_command"] != "usage" {
        let spent = result["num_turns"].as_i64().unwrap_or(0) > 0
            || result["usage"]["output_tokens"].as_i64().unwrap_or(0) > 0;
        return if spent || result["is_error"] == false {
            Reply::NotACommand
        } else {
            Reply::Failed
        };
    }
    if limits.is_empty() {
        Reply::NoReport
    } else {
        Reply::Limits(limits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn stream(report: Value, result: Value) -> String {
        let init = json!({"type": "system", "subtype": "init"});
        let answer = json!({"type": "assistant", "usage_report": report});
        format!("{init}\n{answer}\n{result}\n")
    }

    fn done() -> Value {
        json!({"type": "result", "is_error": false, "num_turns": 0, "local_command": "usage"})
    }

    #[test]
    fn a_report_becomes_limits() {
        let report = json!({"rate_limits": {"limits": [
            {"kind": "session", "group": "session", "percent": 59,
             "resets_at": "2026-11-26T22:30:00.340494+00:00", "scope": null},
            {"kind": "weekly_all", "group": "weekly", "percent": 8.5, "resets_at": null},
            {"kind": "weekly_scoped", "group": "weekly", "percent": 3,
             "scope": {"model": {"display_name": "Opus"}}},
            {"kind": "other", "group": "other", "percent": 1}
        ]}});
        let Reply::Limits(limits) = parse(&stream(report, done())) else {
            panic!("expected limits");
        };
        let labels: Vec<_> = limits.iter().map(|l| l.label.as_str()).collect();
        assert_eq!(labels, ["5 h", "Week", "Week Opus"]);
        assert_eq!(limits[0].used, 59.0);
        assert_eq!(limits[0].resets_at, timestamp("2026-11-26T22:30:00+00:00"));
        assert!(limits[0].resets_at.is_some());
        assert_eq!(limits[1].resets_at, None);
        assert_eq!(limits[0].window, Some(FIVE_HOURS));
    }

    #[test]
    fn signed_out_succeeds_without_a_report() {
        assert_eq!(parse(&stream(Value::Null, done())), Reply::NoReport);
    }

    #[test]
    fn a_model_answer_is_told_apart_from_a_failure() {
        let answered = json!({"type": "result", "is_error": false, "num_turns": 1});
        assert_eq!(parse(&answered.to_string()), Reply::NotACommand);
        let failed = json!({"type": "result", "is_error": true, "num_turns": 0});
        assert_eq!(parse(&failed.to_string()), Reply::Failed);
        assert_eq!(parse("command not found"), Reply::Failed);
    }

    #[test]
    fn the_account_is_its_plan_and_email() {
        let signed_in =
            r#"{"loggedIn": true, "email": "me@example.com", "subscriptionType": "max"}"#;
        assert_eq!(
            parse_account(signed_in).as_deref(),
            Some("Max · me@example.com")
        );
        assert_eq!(
            parse_account(r#"{"loggedIn": false}"#).as_deref(),
            Some("Signed out")
        );
        assert_eq!(parse_account("unknown command"), None);
    }
}
