# ADR-0001: Slint for the interface

Status: accepted

## Context

The app sits in the tray all day, so memory matters more than visual effects.

## Options

| Option | For | Against |
| --- | --- | --- |
| Slint | Native, with tray icons built in | Its own `.slint` language; licence conditions |
| Tauri 2 | Web tools and styling | WebView2 uses far more memory for a small panel |
| egui | Everything in Rust | Looks like an internal tool; tray and windows by hand |

## Decision

Slint with its software renderer, under its royalty-free licence. That licence
asks for attribution, which is in the README.

## Consequences

The app uses about 5 MB of private memory. Removing the attribution would break
the licence.
