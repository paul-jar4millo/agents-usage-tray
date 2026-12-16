//! The settings view: which accounts are tracked, and how each one looks.

use super::{App, State, on_ui, rgb, sync, with};
use crate::providers::{Color, Kind, Provider, icon_letter};
use crate::{FoundRow, Panel, ProviderRow};
use slint::VecModel;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

pub struct Settings {
    rows: Rc<VecModel<ProviderRow>>,
    found_rows: Rc<VecModel<FoundRow>>,
    /// Accounts on this PC that are not tracked.
    pub found: Vec<Provider>,
    /// Who is signed in, by account ID. Kept in memory only.
    pub people: HashMap<String, String>,
}

impl Settings {
    pub fn new(panel: &Panel) -> Self {
        let rows = Rc::new(VecModel::default());
        let found_rows = Rc::new(VecModel::default());
        panel.set_accounts(rows.clone().into());
        panel.set_found(found_rows.clone().into());
        panel.set_colors(super::model(Color::ALL.map(rgb).to_vec()));
        panel.set_color_names(super::model(
            Color::ALL.map(|c| format!("{c:?}").into()).to_vec(),
        ));
        Self {
            rows,
            found_rows,
            found: Vec::new(),
            people: HashMap::new(),
        }
    }
}

pub fn connect(panel: &Panel) {
    panel.on_open_settings(|| {
        with(|app| {
            app.panel.set_settings(true);
            app.scan();
            app.render();
        });
    });
    panel.on_toggle_account(|index, on| {
        with(|app| {
            if let Some(provider) = app.config.providers.get_mut(index as usize) {
                provider.enabled = on;
                app.accounts_changed();
            }
        });
    });
    panel.on_save_account(|index, name, letter, color| {
        with(|app| app.edit(index as usize, &name, &letter, color as usize));
    });
    panel.on_remove_account(|index| {
        with(|app| app.remove(index as usize));
    });
    panel.on_sign_in(|index| {
        with(|app| {
            if let Some(provider) = app.config.providers.get(index as usize) {
                app.sign_in(provider.clone());
            }
        });
    });
    panel.on_add_found(|index| {
        with(|app| {
            if let Some(provider) = app.settings.found.get(index as usize) {
                app.add(provider.clone());
            }
        });
    });
    panel.on_add_claude(|name| {
        with(|app| app.add_claude(&name));
    });
}

impl App {
    /// Looks for accounts again and asks the CLIs who is signed in.
    pub fn scan(&mut self) {
        self.settings.found = self.config.untracked();
        for provider in self.config.providers.iter().chain(&self.settings.found) {
            if self.settings.people.contains_key(&provider.id) {
                continue;
            }
            let (config, provider) = (self.config.clone(), provider.clone());
            std::thread::spawn(move || {
                if let Some(person) = provider.account(&config) {
                    on_ui(move |app| {
                        app.settings.people.insert(provider.id, person);
                        app.render();
                    });
                }
            });
        }
    }

    /// The person signed in, or else the CLI that is asked.
    fn person(&self, provider: &Provider) -> String {
        if let Some(person) = self.settings.people.get(&provider.id) {
            return person.clone();
        }
        format!("{} CLI", provider.kind.cli_name().1)
    }

    pub fn render_settings(&self) {
        let rows = self
            .config
            .providers
            .iter()
            .map(|provider| ProviderRow {
                name: provider.name.as_str().into(),
                letter: provider.letter.to_string().into(),
                color: Color::ALL
                    .iter()
                    .position(|c| *c == provider.color)
                    .unwrap_or_default() as i32,
                enabled: provider.enabled,
                account: self.person(provider).into(),
            })
            .collect();
        sync(&self.settings.rows, rows);
        let found = self.settings.found.iter().map(|provider| FoundRow {
            name: provider.name.as_str().into(),
            account: self.person(provider).into(),
        });
        sync(&self.settings.found_rows, found.collect());

        let missing: Vec<String> = Kind::ALL
            .into_iter()
            .filter(|kind| self.config.program(*kind).is_none())
            .map(|kind| {
                let (product, command) = kind.cli_name();
                format!("{product} is not installed ({command} was not found).")
            })
            .collect();
        self.panel.set_missing(missing.join(" ").into());
        self.panel
            .set_can_add_claude(self.config.program(Kind::Claude).is_some());
    }

    /// Saves the accounts and brings icons, figures and panel in line.
    fn accounts_changed(&mut self) {
        self.notice = self.config.save().err().unwrap_or_default();
        self.settings.found = self.config.untracked();
        self.sync_trays();
        self.refresh(super::EVERY);
    }

    fn add(&mut self, provider: Provider) -> bool {
        let added = self.config.add(provider);
        if added {
            self.states.push(State::default());
            self.accounts_changed();
        }
        added
    }

    fn edit(&mut self, index: usize, name: &str, letter: &str, color: usize) {
        let Some(provider) = self.config.providers.get_mut(index) else {
            return;
        };
        // An empty field keeps what it had.
        if !name.trim().is_empty() {
            provider.name = name.trim().into();
        }
        provider.letter = icon_letter(letter).unwrap_or(provider.letter);
        provider.color = *Color::ALL.get(color).unwrap_or(&provider.color);
        self.accounts_changed();
    }

    fn remove(&mut self, index: usize) {
        if index < self.config.providers.len() {
            self.config.providers.remove(index);
            self.states.remove(index);
            // The list would otherwise reuse this row, and its open editor,
            // for the next account.
            self.settings.rows.remove(index);
            self.accounts_changed();
        }
    }

    /// Starts a second Claude Code account in a folder of its own.
    fn add_claude(&mut self, name: &str) {
        let slug: Vec<String> = name
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_ascii_lowercase)
            .collect();
        if slug.is_empty() {
            self.notice = "Give the new account a name, such as Work".into();
            return self.render();
        }
        let folder: PathBuf =
            crate::providers::env_dir("USERPROFILE").join(format!(".claude-{}", slug.join("-")));
        let mut provider = Provider::claude(Some(folder.clone()));
        provider.name = name.trim().into();
        if let Err(error) = std::fs::create_dir_all(&folder) {
            self.notice = format!("Could not create {}: {error}", folder.display());
            return self.render();
        }
        if self.add(provider.clone()) {
            self.sign_in(provider);
        } else {
            self.notice = format!("{} is already in the list", provider.name);
            self.render();
        }
    }

    fn sign_in(&mut self, provider: Provider) {
        let config = self.config.clone();
        std::thread::spawn(move || {
            let result = provider.sign_in(&config);
            on_ui(move |app| {
                app.settings.people.remove(&provider.id);
                if let Some(index) = app
                    .config
                    .providers
                    .iter()
                    .position(|p| p.id == provider.id)
                {
                    app.states[index].asked_at = 0;
                }
                app.notice = result.err().unwrap_or_default();
                app.scan();
                app.refresh(super::EVERY);
            });
        });
    }
}
