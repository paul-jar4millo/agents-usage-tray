# How to troubleshoot and uninstall

## Fix a problem

| Symptom | Cause and fix |
| --- | --- |
| An icon is hidden behind `^` | Drag it next to the clock, or turn it on in Windows Settings > Personalization > Taskbar |
| "No limits reported" or "claude failed" | Usually signed out: open the account in the settings and press **Sign in**. If you are signed in, update the CLI |
| "is not installed" | The CLI is in an unusual folder: set `claudePath` or `agyPath` in [config.json](../reference/configuration.md) |
| "did not run /usage as a command" | Update Claude Code, then quit and start the app again |
| "did not answer in time" | The CLI took more than 90 seconds. Run it in a terminal to see why |
| No limits for Antigravity with `AGY_CLI_FORCE_FILE_TOKEN_STORAGE` | The app runs `agy` with its own profile, which cannot see that file. Remove the variable |
| An account is missing from **Found on this PC** | Only `~/.claude` and `~/.claude-*` folders that are signed in appear |
| "Invalid settings" | Your file is now `config.invalid.json`. Fix it and rename it back while the app is closed |

For anything else, open an issue. Leave out emails and tokens.

## Uninstall

1. Open Windows Settings > Apps > Installed apps.
2. Choose **Agents Usage Tray > Uninstall**. This also removes its settings.

For the portable version, turn off **Start with Windows**, quit the app, and
delete the executable and `%APPDATA%\agents-usage-tray`.

Neither way touches your CLIs. To forget an account that you added from the
settings, delete its `%USERPROFILE%\.claude-<name>` folder.
