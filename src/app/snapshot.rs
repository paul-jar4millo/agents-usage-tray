//! Draws the real panel into memory: no window, tray icon, input device, CLI
//! or user setting is touched. Clicks and keys are events sent to that
//! offscreen window. Images go to `AGENTS_USAGE_TRAY_SNAPSHOT_DIR` as PPM.

use super::*;
use crate::Palette;
use crate::providers::{FIVE_HOURS, WEEK};
use slint::language::ColorScheme;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{LogicalPosition, PhysicalSize, PlatformError, Rgb8Pixel};
use std::path::{Path, PathBuf};

/// Twice the logical size, for sharp images.
const SCALE: f32 = 2.0;

struct Offscreen(Rc<MinimalSoftwareWindow>);

impl Platform for Offscreen {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.0.clone())
    }
}

/// Draws the panel at the height it asks for, which it only knows once its
/// content has been laid out.
fn shoot(window: &MinimalSoftwareWindow, file: &Path) {
    let mut size = (0, 0);
    let mut buffer = Vec::new();
    for _ in 0..3 {
        slint::platform::update_timers_and_animations();
        let (width, height) =
            with(|app| (app.panel.get_panel_width(), app.panel.get_panel_height())).unwrap();
        size = ((width * SCALE) as u32, (height * SCALE) as u32);
        window.set_size(PhysicalSize::new(size.0, size.1));
        buffer = vec![Rgb8Pixel::default(); (size.0 * size.1) as usize];
        window.request_redraw();
        window.draw_if_needed(|renderer| {
            renderer.render(&mut buffer, size.0 as usize);
        });
    }
    let mut out = format!("P6 {} {} 255\n", size.0, size.1).into_bytes();
    out.extend(buffer.iter().flat_map(|p| [p.r, p.g, p.b]));
    std::fs::write(file, out).unwrap();
}

fn click(window: &MinimalSoftwareWindow, x: f32, y: f32) {
    let position = LogicalPosition::new(x, y);
    let button = PointerEventButton::Left;
    window.dispatch_event(WindowEvent::PointerMoved { position });
    window.dispatch_event(WindowEvent::PointerPressed { position, button });
    window.dispatch_event(WindowEvent::PointerReleased { position, button });
    slint::platform::update_timers_and_animations();
}

fn escape(window: &MinimalSoftwareWindow) {
    let text = slint::platform::Key::Escape.into();
    window.dispatch_event(WindowEvent::KeyPressed { text });
    slint::platform::update_timers_and_animations();
}

fn limit(label: &str, used: f64, resets_at: Option<i64>, window: i64) -> Limit {
    Limit {
        label: label.into(),
        used,
        resets_at,
        window: Some(window),
    }
}

/// Synthetic figures shaped like the real replies.
fn sample_app(now: i64) -> App {
    let mut config = Config::default();
    config.add(Provider::claude(None));
    config.add(Provider::claude(Some("C:/sample/.claude-work".into())));
    config.add(Provider::antigravity());
    let mut app = App::new(config, new_panel().unwrap());
    let limits = [
        vec![
            limit("5 h", 42.0, Some(now + 2 * 3600 + 900), FIVE_HOURS),
            limit("Week", 18.0, Some(now + 4 * 86_400 + 7300), WEEK),
        ],
        vec![
            limit("5 h", 76.0, Some(now + 3600 + 1500), FIVE_HOURS),
            limit("Week", 93.0, Some(now + 86_400 + 3700), WEEK),
        ],
        vec![
            limit("Gemini · 5 h", 8.0, Some(now + 4 * 3600), FIVE_HOURS),
            limit("Gemini · Week", 31.0, Some(now + 5 * 86_400), WEEK),
            limit("Claude/GPT · Week", 0.0, None, WEEK),
        ],
    ];
    for (state, limits) in app.states.iter_mut().zip(limits) {
        state.reading = Some(Reading { limits, at: now });
        state.asked_at = now;
    }
    app
}

/// A home folder with one more account, and CLIs that cannot run.
fn fake_home(folder: &Path) {
    let home = folder.join("home");
    let _ = std::fs::remove_dir_all(&home);
    let bin = home.join(".local/bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join("claude.exe"), "").unwrap();
    std::fs::create_dir_all(home.join("agy/bin")).unwrap();
    std::fs::write(home.join("agy/bin/agy.exe"), "").unwrap();
    std::fs::create_dir_all(home.join(".claude-studio")).unwrap();
    std::fs::write(home.join(".claude-studio/.credentials.json"), "").unwrap();
    for name in ["USERPROFILE", "APPDATA", "LOCALAPPDATA", "PATH"] {
        // SAFETY: CI and the README run this test alone, on one thread.
        unsafe { std::env::set_var(name, &home) };
    }
}

#[test]
#[ignore = "writes images; set AGENTS_USAGE_TRAY_SNAPSHOT_DIR and run with --ignored"]
fn panel_renders_and_reacts_offscreen() {
    let folder = PathBuf::from(
        std::env::var_os("AGENTS_USAGE_TRAY_SNAPSHOT_DIR").expect("AGENTS_USAGE_TRAY_SNAPSHOT_DIR"),
    );
    fake_home(&folder);
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    // This must succeed before any component exists; otherwise a real window
    // could open, so the test stops here.
    slint::platform::set_platform(Box::new(Offscreen(window.clone()))).expect("offscreen platform");
    window.dispatch_event(WindowEvent::ScaleFactorChanged {
        scale_factor: SCALE,
    });

    APP.set(Some(sample_app(Utc::now().timestamp())));
    let scheme = |scheme| {
        with(|app| app.panel.global::<Palette>().set_color_scheme(scheme));
    };
    scheme(ColorScheme::Light);
    with(|app| {
        app.panel.show().unwrap();
        app.render();
    });
    shoot(&window, &folder.join("usage-light.ppm"));
    scheme(ColorScheme::Dark);
    shoot(&window, &folder.join("usage-dark.ppm"));

    // The settings button, in the top right corner.
    click(&window, 336.0, 28.0);
    let settings = || with(|app| app.panel.get_settings()).unwrap();
    assert!(settings(), "the button opens the settings");
    with(|app| {
        let people = [
            ("claude", "Max · me@example.com"),
            ("claude-work", "Team · me@work.example"),
            ("claude-studio", "Pro · studio@example.com"),
        ];
        app.settings.people = people.map(|(a, b)| (a.into(), b.into())).into();
        app.render();
    });
    shoot(&window, &folder.join("settings-dark.ppm"));
    scheme(ColorScheme::Light);
    shoot(&window, &folder.join("settings-light.ppm"));
    let accounts = || with(|app| app.config.providers.clone()).unwrap();
    assert_eq!(with(|app| app.settings.found.len()), Some(1));

    // The first account's arrow opens its editor, and its switch hides it.
    click(&window, 276.0, 112.0);
    shoot(&window, &folder.join("settings-edit.ppm"));
    click(&window, 322.0, 112.0);
    assert!(!accounts()[0].enabled, "the switch hides the account");

    let panel = with(|app| app.panel.clone_strong()).unwrap();
    panel.invoke_save_account(0, "Home".into(), "home".into(), 3);
    panel.invoke_add_found(0);
    panel.invoke_remove_account(1);
    let (seen, saved) = (accounts(), Config::load().0.providers);
    assert_eq!(seen, saved, "every change is saved");
    let names: Vec<_> = seen.iter().map(|p| (p.name.as_str(), p.letter)).collect();
    assert_eq!(
        names,
        [("Home", 'H'), ("Antigravity", 'A'), ("Claude Studio", 'S')]
    );

    escape(&window);
    assert!(!settings(), "Esc leaves the settings");
    escape(&window);
    assert_eq!(
        with(|app| app.visible()),
        Some(false),
        "Esc closes the panel"
    );
    APP.set(None);
}
