# Reference: configuration and files

## config.json

The panel's settings write `%APPDATA%\agents-usage-tray\config.json`. Edit it by
hand only while the app is closed. A file with unknown keys or invalid JSON is
moved to `config.invalid.json` and replaced by the detected accounts.

```json
{
  "providers": [
    {
      "id": "claude-work",
      "kind": "claude",
      "name": "Claude Work",
      "letter": "W",
      "color": "gold",
      "enabled": true,
      "configDir": "C:\\Users\\me\\.claude-work"
    }
  ]
}
```

| Key | Meaning |
| --- | --- |
| `providers` | The accounts, in the order shown. When it is empty, the app detects them at startup |
| `claudePath`, `agyPath` | Full path of the CLI. Only needed when it is neither in its usual folder nor in `PATH` |

Each account has:

| Key | Meaning |
| --- | --- |
| `id` | Any unique name. Detected accounts use the name of their folder |
| `kind` | `claude` or `antigravity` |
| `name`, `letter` | Texts of the panel and the icon. The letter is one of A-Z or 0-9 |
| `color` | `blue`, `gold`, `teal`, `violet`, `rose` or `green` |
| `enabled` | `false` hides the account and stops asking for it |
| `configDir` | Claude Code only: the folder of an account other than `~/.claude` |

## Files

Everything is in `%APPDATA%\agents-usage-tray`:

| Path | Content |
| --- | --- |
| `config.json` | The settings |
| `claude\`, `agy\` | Empty folders where the CLIs start, so they read no project |
| `agy-home\` | The app's own `agy` profile; safe to delete |

An account added from the settings also gets a `%USERPROFILE%\.claude-<name>`
folder, which belongs to Claude Code.

## Registry

**Start with Windows** is the value `agents-usage-tray` in
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
