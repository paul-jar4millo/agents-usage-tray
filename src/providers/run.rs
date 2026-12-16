//! Starts the CLIs: no window, no inherited session, and never waiting longer
//! than needed.

use super::Kind;
use crate::config::Config;
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

const CREATE_NEW_CONSOLE: u32 = 0x10;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const TIMEOUT: Duration = Duration::from_secs(90);
/// How long to wait for the rest of the output once the CLI has ended.
const GRACE: Duration = Duration::from_secs(2);

/// Settings of a Claude Code or Anthropic session. A CLI started by the app
/// must not inherit them: they could point it at another account or host.
fn is_session_variable(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    name.starts_with("CLAUDE") || name.starts_with("ANTHROPIC")
}

/// A CLI with no inherited session, in an empty folder so that it picks up no
/// project as context.
pub fn command(config: &Config, kind: Kind) -> Result<Command, String> {
    let (product, name) = kind.cli_name();
    let program = config
        .program(kind)
        .ok_or_else(|| format!("{product} is not installed: {name} was not found"))?;
    let folder = crate::config::data_dir().join(name);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let mut command = Command::new(program);
    command.current_dir(folder);
    for (name, _) in std::env::vars_os() {
        if name.to_str().is_some_and(is_session_variable) {
            command.env_remove(name);
        }
    }
    Ok(command)
}

/// Runs a CLI in a console window of its own until it ends.
pub fn in_console(mut command: Command) -> std::io::Result<()> {
    command
        .creation_flags(CREATE_NEW_CONSOLE)
        .status()
        .map(|_| ())
}

/// Runs a CLI without a window and returns what it printed.
pub fn output(command: Command, name: &str) -> Result<String, String> {
    capture(command, TIMEOUT)
        .map_err(|e| format!("Could not run {name}: {e}"))?
        .ok_or_else(|| format!("{name} did not answer in time"))
}

/// `None` means the CLI had to be killed for taking too long. A process the
/// CLI leaves behind can hold the pipe open, so the end of the CLI, not the
/// end of the pipe, finishes the wait.
fn capture(mut command: Command, timeout: Duration) -> std::io::Result<Option<String>> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;
    let mut stdout = child.stdout.take().expect("stdout is piped");
    let (sender, chunks) = channel();
    std::thread::spawn(move || {
        let mut buffer = [0; 8192];
        while let Ok(size @ 1..) = stdout.read(&mut buffer) {
            if sender.send(buffer[..size].to_vec()).is_err() {
                break;
            }
        }
    });

    let step = Duration::from_millis(50);
    let mut text = Vec::new();
    let mut open = true;
    let mut ended = false;
    let mut deadline = Instant::now() + timeout;
    while open || !ended {
        if !ended && child.try_wait()?.is_some() {
            ended = true;
            deadline = Instant::now() + GRACE;
        }
        if Instant::now() >= deadline {
            if ended {
                break;
            }
            let _ = child.kill();
            let _ = child.wait();
            return Ok(None);
        }
        if open {
            match chunks.recv_timeout(step) {
                Ok(chunk) => text.extend(chunk),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => open = false,
            }
        } else if !ended {
            std::thread::sleep(step);
        }
    }
    Ok(Some(String::from_utf8_lossy(&text).into_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_variables_are_not_inherited() {
        assert!(is_session_variable("ANTHROPIC_BASE_URL"));
        assert!(is_session_variable("CLAUDE_CONFIG_DIR"));
        assert!(is_session_variable("ClaudeCode"));
        assert!(!is_session_variable("PATH"));
    }

    fn cmd(script: &str) -> Command {
        let mut command = Command::new("cmd.exe");
        command.args(["/d", "/c"]).raw_arg(script);
        command
    }

    /// The CLI ends at once but leaves a process holding its output for 12 s.
    #[test]
    fn a_process_left_behind_does_not_block_the_answer() {
        let started = Instant::now();
        let script = "echo hello& start /b ping -n 13 127.0.0.1";
        let text = capture(cmd(script), TIMEOUT).unwrap().unwrap();
        assert!(text.starts_with("hello"));
        assert!(started.elapsed() < Duration::from_secs(8));
    }

    #[test]
    fn a_cli_that_hangs_is_stopped() {
        let text = capture(cmd("ping -n 13 127.0.0.1"), Duration::from_millis(300));
        assert_eq!(text.unwrap(), None);
    }
}
