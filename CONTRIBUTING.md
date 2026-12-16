# Contributing

## Build and test

You need [Rust](https://rustup.rs) and the Visual Studio Build Tools (C++).

```powershell
cargo test
```

```powershell
cargo clippy --all-targets -- -D warnings
```

`.\scripts\install.ps1` builds your copy and installs it.

To check the interface without opening windows, set
`AGENTS_USAGE_TRAY_SNAPSHOT_DIR` to a folder and run
`cargo test panel_renders -- --ignored --test-threads=1`. It draws the panel in
memory in both themes, tests clicks and `Esc`, and saves PPM images. The images
in `docs/images` come from it. It does not cover the tray icons, their menu or
the position of the window.

In a debug build, `cargo run -- --report` prints the limits of each account, and
`cargo run -- --show` opens the panel at startup.

## Code map

| Module | Responsibility |
| --- | --- |
| `main.rs` | Single instance and entry point |
| `config.rs` | App name, data folder and settings |
| `providers/mod.rs` | Accounts: kinds, detection, names and colours |
| `providers/run.rs` | Starts CLIs with no window, no inherited session and a time limit |
| `providers/claude.rs`, `antigravity.rs` | What each CLI is asked and how its answer is read |
| `app.rs` | State on the UI thread, timers, and how the panel opens and closes |
| `app/settings.rs` | What the settings view does |
| `view.rs`, `icon.rs` | Time texts and tray icons |
| `ui/app.slint` | Tray menu, panel and theme |

## Add a provider

1. Check that its official CLI can print the usage without starting a model.
   The app does not read credentials or call private services
   ([ADR-0002](docs/adr/0002-official-clis-only.md)).
2. Trace the processes that the CLI starts. Hiding its window does not hide the
   windows of its children ([ADR-0003](docs/adr/0003-isolated-agy-profile.md)).
3. Add a module in `src/providers/`, a `Kind` and the arms the compiler asks for.
4. Test the parser with a sample reply that has no personal data.

## Propose a change

`main` only takes pull requests, and only when CI passes: format, lints, tests
and the offscreen check of the interface.

## Release

1. In a pull request, set the version in `Cargo.toml` and give it an entry in
   `CHANGELOG.md`.
2. After the merge, wait for CI to pass on `main`.
3. Tag that commit, such as `v0.1.0`, and push the tag. The release workflow
   checks that CI passed, then builds, signs the provenance of the files and
   publishes them.

The app icon comes from `uv run --with pillow scripts/make-icon.py`.
