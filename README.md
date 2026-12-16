# Agents Usage Tray

**All your AI coding plans, one glance away.** A native Windows tray app,
written in Rust, that shows how much of each plan limit you have used. Any
number of providers, any number of accounts.

[![Built with Rust](https://img.shields.io/badge/built_with-Rust-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![CI](https://github.com/paul-jar4millo/agents-usage-tray/actions/workflows/ci.yml/badge.svg)](https://github.com/paul-jar4millo/agents-usage-tray/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/paul-jar4millo/agents-usage-tray)](https://github.com/paul-jar4millo/agents-usage-tray/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/usage-dark.png">
  <img src="docs/images/usage-light.png" width="360" alt="The panel with three accounts. Each limit shows a bar, the percentage used and the time left until it resets.">
</picture>

*Sample data.*

## Why

Usage figures live inside each CLI, so checking them means stopping to type a
command, once per account. This app keeps one icon per account next to the
clock, with a ring that fills as you use the plan.

- **As many as you use.** Every provider and account gets its own icon and card,
  with the name, letter and colour you choose.
- **Nothing to configure.** It finds the CLIs you have and the accounts signed
  in to them.
- **No credentials.** It asks the official CLIs and never reads your tokens.
- **Open to new providers.** Each one is a small Rust module:
  [add yours](CONTRIBUTING.md#add-a-provider).

## Built with Rust

The app sits in your tray all day, so it has to cost almost nothing:

- **About 5 MB of private memory**, measured with three accounts. The CLIs only
  run for a few seconds every 10 minutes. No Electron, no WebView, no garbage
  collector.
- **One native executable.** No runtime to install and no background service.
- **Opens at once.** The window is ready before you click, so it appears in a
  single frame.
- **Safe by default.** Plain Rust, except for a few commented `unsafe` calls to
  the Windows API.

The interface uses [Slint](https://slint.dev), a UI toolkit also written in
Rust.

## Supported providers

| Provider | Asked through | Several accounts |
| --- | --- | --- |
| [Claude Code](https://code.claude.com/docs) | `claude` | Yes |
| [Antigravity](https://antigravity.google/docs/cli) | `agy` | No, the CLI keeps one sign-in |

Missing yours? Open an issue, or
[add it](CONTRIBUTING.md#add-a-provider) if its CLI can report usage.

## Install

You need Windows 10 or 11 (x64) and the CLI of at least one supported provider,
signed in.

1. Download the `setup.exe` from the
   [latest release](https://github.com/paul-jar4millo/agents-usage-tray/releases/latest)
   and run it. It needs no administrator rights.
2. If Windows hides the new icons behind the `^` arrow, drag them next to the
   clock.

There is also a portable `.zip`. The files are not code-signed, so SmartScreen
may warn you: choose **More info > Run anyway**, after comparing the file with
`SHA256SUMS.txt` if you want to be sure.

Releases after 0.1.0 also carry a signed proof that GitHub built them from this
repository. To check it, use the [GitHub CLI](https://cli.github.com):

```powershell
gh attestation verify <file> --repo paul-jar4millo/agents-usage-tray
```

## Use

| To | Do |
| --- | --- |
| See every limit | Left-click an icon. Click again, press `Esc` or switch window to close it |
| See one account | Hover its icon |
| Refresh now | Press the refresh button, or right-click an icon > Refresh |
| Quit or start with Windows | Right-click an icon |

The ring and the bars turn amber from 70 % and red from 90 %. Figures refresh
every 10 minutes, and when you open the panel.

### Accounts

The settings button in the panel lists your accounts:

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/settings-dark.png">
  <img src="docs/images/settings-light.png" width="360" alt="The settings, with a switch per account, an account found on this PC, and a field to add another Claude account.">
</picture>

- Use the switch to show or hide an account. Open the arrow to change its name,
  letter and colour.
- Accounts you signed in to later appear under **Found on this PC**.
- To add another Claude Code subscription, type a name under **Add another Claude
  account** and sign in. The app creates the folder `~/.claude-<name>` for it.
  To use that account in a terminal, set `CLAUDE_CONFIG_DIR` to that folder.

## Documentation

| I want to | Read |
| --- | --- |
| Fix a problem or uninstall | [Troubleshooting](docs/how-to/troubleshoot.md) |
| Look up settings and files | [Configuration and files](docs/reference/configuration.md) |
| Know what it runs on my PC | [How it works](docs/explanation/how-it-works.md) |
| Know why it is built this way | [Decision records](docs/adr/) |
| See what changed | [Changelog](CHANGELOG.md) |

## Contributing

Bug reports and pull requests are welcome.
[CONTRIBUTING.md](CONTRIBUTING.md) explains how to build, test and add a
provider.

## License

[MIT](LICENSE). Slint is used under its royalty-free licence.

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)

This is an independent project, not affiliated with or endorsed by any provider.
Product names belong to their owners.
