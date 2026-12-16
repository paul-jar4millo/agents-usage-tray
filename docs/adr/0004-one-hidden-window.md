# ADR-0004: one window, shown and hidden

Status: accepted

## Context

The panel should feel like part of the taskbar. Creating a window per click made
it appear late and then jump into place.

## Options

| Option | For | Against |
| --- | --- | --- |
| One hidden window, no transitions | Opens complete, in one frame | Needs Slint's `unstable-winit-030` feature |
| One hidden window with the Windows fade | Less code | Only some openings fade |
| A custom slide | Any motion | More code, and slower to read the figures |

## Decision

Create the window at startup, then only show and hide it, with the DWM
transitions off. It closes when it loses the focus. Pressing a tray icon also
takes the focus, so a click within 500 ms leaves the panel closed.

## Consequences

`unstable-winit-030` can change in any minor Slint release, so `Cargo.toml` pins
`~1.19`.
