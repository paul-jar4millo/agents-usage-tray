# ADR-0005: detect accounts instead of asking for them

Status: accepted

## Context

Accounts were fixed in the code. Other people have other CLIs and other
accounts, and should not need to edit a file to start.

## Options

| Option | For | Against |
| --- | --- | --- |
| Detect on the first run, then edit in the panel | Works at once; every choice can be changed | The app has to know where each CLI keeps its accounts |
| Detect on every start | No settings to keep | An account that was removed comes back |
| A form with paths | Works with any layout | The user has to know what the CLI already knows |

## Decision

On the first run the app saves the accounts it finds. Later ones are offered
under "Found on this PC", and nothing is added without a click. Signing in is
left to the CLI, in its own window.

A Claude Code account is a `~/.claude` or `~/.claude-*` folder that contains a
credentials file. The app checks that the file exists and does not open it.

## Consequences

Accounts in other folders need `configDir` in `config.json`. If Claude Code
renames its credentials file, detection stops, but saved accounts keep working.
