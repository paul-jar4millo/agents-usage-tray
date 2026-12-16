# ADR-0003: run `agy` with a profile of its own

Status: accepted

## Context

A console window flashed every 10 minutes. The app hides the window of the CLI
it starts, so it came from a grandchild: `agy` starts every MCP server of the
user's configuration even to report usage, and its updater opens a console.
`agy` has no option to skip either.

## Options

| Option | For | Against |
| --- | --- | --- |
| A separate `USERPROFILE`, and no auto-update for these requests | Starts nothing else; the user's configuration stays as it is | Relies on `agy` keeping its sign-in outside the profile |
| Disable MCP servers in the user's configuration | Simple | Changes the `agy` they work with |
| Accept it | No work | A flashing window, and servers started all day |

## Decision

Use `%APPDATA%\agents-usage-tray\agy-home` as the profile, and set
`AGY_CLI_DISABLE_AUTO_UPDATE`. The sign-in still works because `agy` keeps it in
the Windows Credential Manager.

## Consequences

Traced with agy 1.5.30: the request starts only its own hidden console host. If
`agy` moves its sign-in into a file, the app will report no limits.

Any new provider needs the same trace.
