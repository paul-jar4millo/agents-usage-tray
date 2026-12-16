#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod config;
mod icon;
mod providers;
mod view;

slint::include_modules!();

/// True when no other copy of the app is running. The mutex handle is
/// intentionally kept until the process ends.
fn first_instance() -> bool {
    use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;
    let name: Vec<u16> = format!("Local\\{}\0", config::APP_ID)
        .encode_utf16()
        .collect();
    // SAFETY: `name` is NUL-terminated and no security attributes are passed.
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        !handle.is_null() && GetLastError() != ERROR_ALREADY_EXISTS
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Diagnostics for debug builds, which have a console.
    if std::env::args().any(|a| a == "--report") {
        app::report();
        return Ok(());
    }
    if !first_instance() {
        return Ok(());
    }
    app::run()
}
