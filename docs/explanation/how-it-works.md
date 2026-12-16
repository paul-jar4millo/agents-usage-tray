# How it works

## Where the figures come from

| Provider | What the app runs |
| --- | --- |
| Claude Code | `claude -p /usage --output-format stream-json --verbose --no-session-persistence --safe-mode --strict-mcp-config` |
| Claude Code, in the settings | `claude auth status`, for the plan and email shown under each account |
| Antigravity | `agy usage --json` |

The CLIs answer these commands themselves, without starting a model, so asking
costs no quota. They use their own sign-in. The app never opens a credentials
file: to detect a Claude Code account it only checks that one exists. It makes
no network request of its own, and it keeps emails in memory only.

The layout of these replies is not documented. If one changes, the account
shows an error and keeps its last figures.

## Precautions

- **No quota spent by accident.** If a version of `claude` does not treat
  `/usage` as a command, it could send it to a model as a prompt. The app
  notices, and stops asking until it restarts.
- **The right account.** `CLAUDE*` and `ANTHROPIC*` variables inherited from
  your session are removed, and each extra account is chosen with
  `CLAUDE_CONFIG_DIR`.
- **None of your tools started.** `--safe-mode` and `--strict-mcp-config` skip
  your Claude Code hooks, plugins and MCP servers. `agy` has no such option, so
  it runs with an empty profile
  ([ADR-0003](../adr/0003-isolated-agy-profile.md)).
- **No endless waits.** A CLI that takes more than 90 seconds is stopped, and
  one that leaves a process behind does not hold the answer back.

## What the percentage means

It is the share of the limit already used, as the provider reports it. The ring
of an icon shows the most used limit of that account. A limit whose window has
ended shows a dash until new figures arrive.
