//! "Start with Windows" through the current user's `Run` registry key.

use crate::config::APP_ID;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE: &str = APP_ID;

fn reg(args: &[&str]) -> bool {
    Command::new("reg.exe")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .is_ok_and(|status| status.success())
}

pub fn is_enabled() -> bool {
    reg(&["query", KEY, "/v", VALUE])
}

pub fn set(enabled: bool) -> Result<(), String> {
    let done = if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let command = format!("\"{}\"", exe.display());
        reg(&[
            "add", KEY, "/v", VALUE, "/t", "REG_SZ", "/d", &command, "/f",
        ])
    } else {
        reg(&["delete", KEY, "/v", VALUE, "/f"])
    };
    done.then_some(())
        .ok_or_else(|| "Could not change Start with Windows".into())
}
