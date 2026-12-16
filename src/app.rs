//! UI state. Everything here runs on the UI thread; CLIs run on worker threads
//! that post their results back with `on_ui`.

mod settings;

use crate::config::Config;
use crate::providers::{Color, EVERY, Limit, Provider, Reading};
use crate::{LimitRow, Panel, ProviderCard, Tray, autostart, icon, view};
use chrono::Utc;
use slint::winit_030::winit::event::WindowEvent;
use slint::winit_030::winit::platform::windows::{CornerPreference, WindowAttributesExtWindows};
use slint::winit_030::{EventResult, WinitWindowAccessor};
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// How often the app checks which accounts are due.
const TICK: Duration = Duration::from_secs(60);
/// Opening the panel refreshes figures older than this.
const STALE_ON_OPEN: i64 = 60;
/// Pressing a tray icon takes the focus from the panel, which closes it before
/// the click arrives. A click this soon afterwards is the one that closed it.
const BLUR_CLICK: Duration = Duration::from_millis(500);
/// Space between the panel and the edges of the work area.
const MARGIN: f32 = 12.0;

/// What the app knows about one account.
#[derive(Default)]
struct State {
    /// The last good reading; kept when a later request fails.
    reading: Option<Reading>,
    error: String,
    loading: bool,
    asked_at: i64,
    tray: Option<Tray>,
}

struct App {
    config: Config,
    /// One entry per account in `config.providers`, in the same order.
    states: Vec<State>,
    /// The app's own icon, shown when no account has one.
    fallback: Option<Tray>,
    /// One window for the whole run, only shown and hidden: it opens at once.
    panel: Panel,
    cards: Rc<VecModel<ProviderCard>>,
    settings: settings::Settings,
    /// When the panel last closed because it lost the focus.
    blurred_at: Option<Instant>,
    autostart: bool,
    notice: String,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn with<R>(action: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with_borrow_mut(|app| app.as_mut().map(action))
}

fn on_ui(action: impl FnOnce(&mut App) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        with(action);
    });
}

fn rgb(color: Color) -> slint::Color {
    let [r, g, b] = color.rgb();
    slint::Color::from_rgb_u8(r, g, b)
}

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}

/// Updates a list in place, so an open editor keeps what is being typed.
fn sync<T: Clone + PartialEq + 'static>(list: &VecModel<T>, items: Vec<T>) {
    while list.row_count() > items.len() {
        list.remove(list.row_count() - 1);
    }
    for (index, item) in items.into_iter().enumerate() {
        match list.row_data(index) {
            None => list.push(item),
            Some(old) if old != item => list.set_row_data(index, item),
            Some(_) => {}
        }
    }
}

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    // A flyout, not an application window: no taskbar button, rounded corners.
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .with_winit_window_attributes_hook(|attributes| {
            attributes
                .with_skip_taskbar(true)
                .with_corner_preference(CornerPreference::Round)
        })
        .select()?;
    let (config, error) = Config::load();
    let mut app = App::new(config, new_panel()?);
    app.notice = error.unwrap_or_default();
    app.autostart = autostart::is_enabled();
    app.sync_trays();
    // Makes the event loop create the native window now, still hidden, so the
    // first click does not wait for it.
    app.panel.show()?;
    app.panel.hide()?;
    APP.set(Some(app));

    slint::Timer::single_shot(Duration::ZERO, || {
        with(|app| {
            app.refresh(EVERY);
            if std::env::args().any(|a| a == "--show") {
                app.open_panel(false);
            }
        });
    });
    let tick = slint::Timer::default();
    tick.start(slint::TimerMode::Repeated, TICK, || {
        // The timer may fire a moment early, hence the margin. Rendering also
        // moves the countdowns when nothing is due.
        with(|app| app.refresh(EVERY - 5));
    });

    slint::run_event_loop_until_quit()?;
    APP.set(None);
    Ok(())
}

fn new_tray() -> Result<Tray, slint::PlatformError> {
    let tray = Tray::new()?;
    tray.on_toggle(|| {
        with(App::toggle_panel);
    });
    tray.on_open(|| {
        with(|app| app.open_panel(false));
    });
    tray.on_settings(|| {
        with(|app| app.open_panel(true));
    });
    tray.on_refresh(|| {
        with(|app| app.refresh(0));
    });
    tray.on_toggle_autostart(|| {
        with(App::toggle_autostart);
    });
    tray.on_quit(|| {
        let _ = slint::quit_event_loop();
    });
    Ok(tray)
}

fn live(limit: &Limit, now: i64) -> bool {
    limit.resets_at.is_none_or(|reset| reset > now)
}

impl App {
    fn new(config: Config, panel: Panel) -> Self {
        let cards = Rc::new(VecModel::default());
        panel.set_providers(cards.clone().into());
        let settings = settings::Settings::new(&panel);
        let mut states = Vec::new();
        states.resize_with(config.providers.len(), State::default);
        Self {
            config,
            states,
            fallback: None,
            panel,
            cards,
            settings,
            blurred_at: None,
            autostart: false,
            notice: String::new(),
        }
    }

    fn accounts(&self) -> impl Iterator<Item = (&Provider, &State)> {
        self.config.providers.iter().zip(&self.states)
    }

    /// Gives every enabled account its icon, and the app one if none has.
    fn sync_trays(&mut self) {
        let mut failed = None;
        for (provider, state) in self.config.providers.iter().zip(&mut self.states) {
            if !provider.enabled {
                state.tray = None;
            } else if state.tray.is_none() {
                state.tray = new_tray().map_err(|e| failed = Some(e)).ok();
            }
        }
        if self.states.iter().any(|s| s.tray.is_some()) {
            self.fallback = None;
        } else if self.fallback.is_none() {
            self.fallback = new_tray().map_err(|e| failed = Some(e)).ok();
        }
        if let Some(error) = failed {
            self.notice = format!("Could not add a tray icon: {error}");
        }
    }

    /// Asks every enabled account whose last request is at least `min_age`
    /// seconds old.
    fn refresh(&mut self, min_age: i64) {
        let now = Utc::now().timestamp();
        for (provider, state) in self.config.providers.iter().zip(&mut self.states) {
            if !provider.enabled || state.loading || now - state.asked_at < min_age {
                continue;
            }
            state.loading = true;
            state.asked_at = now;
            let (config, provider) = (self.config.clone(), provider.clone());
            std::thread::spawn(move || {
                let result = provider.fetch(&config);
                on_ui(move |app| app.apply(&provider.id, result));
            });
        }
        self.render();
    }

    fn apply(&mut self, id: &str, result: Result<Reading, String>) {
        // The account may have been removed in the meantime.
        if let Some(index) = self.config.providers.iter().position(|p| p.id == id) {
            let state = &mut self.states[index];
            state.loading = false;
            match result {
                Ok(reading) => {
                    state.reading = Some(reading);
                    state.error.clear();
                }
                Err(error) => state.error = error,
            }
        }
        self.render();
    }

    fn render(&self) {
        let now = Utc::now().timestamp();
        for (provider, state) in self.accounts() {
            if let Some(tray) = &state.tray {
                state.render_tray(provider, tray, now);
            }
        }
        let trays = self.states.iter().filter_map(|s| s.tray.as_ref());
        for tray in trays.chain(&self.fallback) {
            tray.set_autostart(self.autostart);
        }
        if self.visible() {
            self.render_panel(now);
        }
    }

    fn visible(&self) -> bool {
        self.panel.window().is_visible()
    }

    fn render_panel(&self, now: i64) {
        let cards = self
            .accounts()
            .filter(|(provider, _)| provider.enabled)
            .map(|(provider, state)| state.card(provider, now))
            .collect();
        sync(&self.cards, cards);

        let checking = self.states.iter().any(|s| s.loading);
        let newest = self
            .states
            .iter()
            .filter_map(|s| s.reading.as_ref().map(|r| r.at))
            .max();
        let status = match newest {
            _ if checking => "Checking…".to_string(),
            Some(at) => format!("Updated {}", view::when(at, now)),
            None => "No data".into(),
        };
        self.panel.set_checking(checking);
        self.panel.set_status(status.into());
        self.panel.set_notice(self.notice.as_str().into());
        self.panel.set_autostart(self.autostart);
        self.render_settings();
    }

    /// A click on a tray icon.
    fn toggle_panel(&mut self) {
        let closed_by_this_click = self
            .blurred_at
            .take()
            .is_some_and(|at| at.elapsed() < BLUR_CLICK);
        if closed_by_this_click || self.visible() {
            self.close_panel();
        } else {
            self.open_panel(false);
        }
    }

    fn open_panel(&mut self, settings: bool) {
        self.panel.set_settings(settings);
        if settings {
            self.scan();
        }
        self.refresh(STALE_ON_OPEN);
        // Filled while hidden, so it appears complete.
        self.render_panel(Utc::now().timestamp());
        let window = self.panel.window();
        window.with_winit_window(disable_transitions);
        let _ = self.panel.show();
        // Slint lays the list out on `show`; before that the height is wrong.
        place(&self.panel);
        window.with_winit_window(|w| w.focus_window());
    }

    fn close_panel(&mut self) {
        let _ = self.panel.hide();
    }

    /// The user moved on to another window.
    fn panel_lost_focus(&mut self) {
        if self.visible() {
            self.close_panel();
            self.blurred_at = Some(Instant::now());
        }
    }

    fn toggle_autostart(&mut self) {
        match autostart::set(!self.autostart) {
            Ok(()) => self.notice.clear(),
            Err(error) => self.notice = error,
        }
        self.autostart = autostart::is_enabled();
        self.render();
    }
}

impl State {
    fn limits(&self) -> &[Limit] {
        self.reading.as_ref().map_or(&[], |r| &r.limits)
    }

    /// The most used limit. A window that already reset no longer counts.
    fn worst(&self, now: i64) -> Option<f64> {
        self.limits()
            .iter()
            .filter(|l| live(l, now))
            .map(|l| l.used)
            .reduce(f64::max)
    }

    fn render_tray(&self, provider: &Provider, tray: &Tray, now: i64) {
        tray.set_badge(icon::draw(provider, self.worst(now)));
        let lines: Vec<String> = self
            .limits()
            .iter()
            .map(|l| {
                if live(l, now) {
                    format!("{}: {:.0} %", l.label, l.used)
                } else {
                    format!("{}: reset", l.label)
                }
            })
            .collect();
        let hint = if lines.is_empty() {
            let status = if self.loading {
                "checking…"
            } else {
                "no data"
            };
            format!("{}: {status}", provider.name)
        } else {
            let old = if self.error.is_empty() {
                ""
            } else {
                "\n(older data)"
            };
            format!("{}\n{}{old}", provider.name, lines.join("\n"))
        };
        // Windows shows at most 127 UTF-16 units.
        tray.set_hint(hint.chars().take(120).collect::<String>().into());
        tray.set_lines(model(
            std::iter::once(provider.name.clone())
                .chain(lines)
                .map(Into::into)
                .collect(),
        ));
    }

    fn card(&self, provider: &Provider, now: i64) -> ProviderCard {
        let mut note = Vec::new();
        if !self.error.is_empty() {
            note.push(self.error.clone());
        }
        match &self.reading {
            Some(reading) if !self.error.is_empty() || now - reading.at > 3 * EVERY => {
                note.push(format!("Data from {}", view::when(reading.at, now)));
            }
            None if self.loading => note.push("Checking…".into()),
            _ => {}
        }
        ProviderCard {
            name: provider.name.as_str().into(),
            letter: provider.letter.to_string().into(),
            color: rgb(provider.color),
            note: note.join(" · ").into(),
            failed: !self.error.is_empty(),
            limits: model(self.limits().iter().map(|l| limit_row(l, now)).collect()),
        }
    }
}

fn limit_row(limit: &Limit, now: i64) -> LimitRow {
    let label = limit.label.as_str().into();
    if !live(limit, now) {
        return LimitRow {
            label,
            percent: "—".into(),
            reset: "Already reset".into(),
            ..Default::default()
        };
    }
    let level = icon::level(limit.used);
    // In words too, so the colour is never the only sign.
    let warning = match level {
        2 if limit.used >= 100.0 => Some("Used up"),
        2 => Some("Almost out"),
        1 => Some("High"),
        _ => None,
    };
    let reset = limit
        .resets_at
        .map(|at| format!("resets in {}", view::duration(at - now)));
    let parts: Vec<&str> = warning.into_iter().chain(reset.as_deref()).collect();
    LimitRow {
        label,
        percent: format!("{:.0} %", limit.used).into(),
        fraction: (limit.used / 100.0) as f32,
        level,
        reset: parts.join(" · ").into(),
    }
}

/// Without the fade Windows gives every window, the panel appears and goes in a
/// single frame, which feels faster than any animation.
fn disable_transitions(window: &slint::winit_030::winit::window::Window) {
    use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::Graphics::Dwm::{
        DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute,
    };
    let Ok(RawWindowHandle::Win32(handle)) = window.window_handle().map(|h| h.as_raw()) else {
        return;
    };
    let disabled = 1i32;
    // SAFETY: the handle belongs to `window`, which outlives the call, and the
    // attribute is a four-byte BOOL.
    unsafe {
        DwmSetWindowAttribute(
            handle.hwnd.get() as _,
            DWMWA_TRANSITIONS_FORCEDISABLED as u32,
            (&raw const disabled).cast(),
            size_of::<i32>() as u32,
        );
    }
}

/// Puts the panel in the bottom right corner of the primary screen's work
/// area, next to the tray.
fn place(panel: &Panel) {
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint};
    use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETWORKAREA, SystemParametersInfoW};
    let mut area = RECT::default();
    let (mut dpi, mut dpi_y) = (96, 96);
    // SAFETY: `area`, `dpi` and `dpi_y` are valid for writes, and the monitor
    // handle comes straight from the system.
    unsafe {
        if SystemParametersInfoW(SPI_GETWORKAREA, 0, (&raw mut area).cast(), 0) == 0 {
            return;
        }
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
    }
    // The window has no frame, so its content is its whole size.
    let pixels = |length: f32| (length * dpi as f32 / 96.0).round() as i32;
    let position = slint::PhysicalPosition::new(
        area.right - pixels(panel.get_panel_width() + MARGIN),
        (area.bottom - pixels(panel.get_panel_height() + MARGIN)).max(area.top),
    );
    panel.window().set_position(position);
}

fn new_panel() -> Result<Panel, slint::PlatformError> {
    let panel = Panel::new()?;
    panel.set_version(env!("CARGO_PKG_VERSION").into());
    panel.on_refresh(|| {
        with(|app| {
            app.notice.clear();
            app.refresh(0);
        });
    });
    panel.on_close_panel(|| {
        with(App::close_panel);
    });
    let weak = panel.as_weak();
    panel.on_resized(move || {
        if let Some(panel) = weak.upgrade() {
            place(&panel);
        }
    });
    panel.on_toggle_autostart(|| {
        with(App::toggle_autostart);
    });
    settings::connect(&panel);
    panel.window().on_winit_window_event(|_, event| {
        if matches!(event, WindowEvent::Focused(false)) {
            // Queued: hiding the panel raises this event while `APP` is in use.
            on_ui(App::panel_lost_focus);
        }
        EventResult::Propagate
    });
    Ok(panel)
}

#[cfg(test)]
mod snapshot;

/// Prints the limits of every account, for checking the sources.
pub fn report() {
    let (config, _) = Config::load();
    for provider in &config.providers {
        println!("== {}", provider.name);
        match provider.fetch(&config) {
            Ok(reading) => {
                let now = Utc::now().timestamp();
                for limit in &reading.limits {
                    let row = limit_row(limit, now);
                    println!("   {:<24} {:>6}  {}", row.label, row.percent, row.reset);
                }
            }
            Err(error) => println!("   error: {error}"),
        }
    }
}
