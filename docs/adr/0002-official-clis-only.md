# ADR-0002: ask the official CLIs, never read credentials

Status: accepted

## Context

Neither provider documents a service for the plan limits. The figures are in
their CLIs and in the private services those CLIs call.

## Options

| Option | For | Against |
| --- | --- | --- |
| Run the official CLI | No credential handled; the CLI renews its own session | Starts a process; its reply is not a documented contract |
| Call the private service with the CLI's token | One HTTP request | The app handles tokens; undocumented and easy to break |
| Estimate from local session files | Works offline | Misses other devices; the limits themselves are unknown |

## Decision

Run the official CLIs. This is the principle of least privilege: a token the app
never holds cannot leak from it.

## Consequences

Each request starts a process, so the app asks every 10 minutes and when the
panel opens. Each account fails on its own and keeps its last figures.
