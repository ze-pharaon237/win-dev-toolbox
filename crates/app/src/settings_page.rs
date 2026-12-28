//! La page Réglages (F-10). Elle modifie les valeurs, c'est l'appli qui les applique et les enregistre.

use std::num::NonZeroU16;

use eframe::egui::{Align, Button, Frame, Layout, Margin, RichText, Theme, Ui};

use crate::{
    folder::AppFolder,
    i18n::{Language, with_version},
    settings::{LogLevel, Settings, ThemeChoice},
    style,
    updates::State,
};

const MAX_WIDTH: f32 = 720.0;
const ROW_PADDING: Margin = Margin::symmetric(16, 12);

/// ADR 0008 : durées proposées. `settings.toml` en accepte d'autres.
const LOG_DAYS: [u16; 4] = [7, 14, 30, 90];

/// Ce que je demande en cliquant, en plus des réglages.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    OpenLogs,
    CheckUpdate,
    InstallUpdate,
}

pub fn show(
    ui: &mut Ui,
    settings: &mut Settings,
    language: Language,
    folder: &AppFolder,
    updates: State,
) -> Option<Request> {
    let texts = &language.texts().settings;
    ui.set_max_width(MAX_WIDTH);
    ui.heading(&texts.title);

    section(ui, &texts.appearance);
    // Sans choix de ma part, c'est le thème de Windows, donc celui qui est affiché.
    let current = match ui.ctx().theme() {
        Theme::Light => ThemeChoice::Light,
        Theme::Dark => ThemeChoice::Dark,
    };
    let themes = [
        (ThemeChoice::Light, &*texts.light),
        (ThemeChoice::Dark, &*texts.dark),
    ];
    if let Some(theme) = choices(ui, &texts.theme, &texts.theme_help, current, themes) {
        settings.theme = Some(theme);
    }
    let languages = Language::ALL.map(|choice| (choice, &*choice.texts().language_name));
    let (name, help) = (&texts.language, &texts.language_help);
    if let Some(choice) = choices(ui, name, help, language, languages) {
        settings.language = Some(choice);
    }

    section(ui, &texts.log);
    // RG-65, RG-66 : sans journal, le niveau n'a pas d'effet.
    let states = [(true, &*texts.enabled), (false, &*texts.disabled)];
    let (name, help) = (&texts.log_enabled, &texts.log_enabled_help);
    if let Some(enabled) = choices(ui, name, help, settings.log_enabled, states) {
        settings.log_enabled = enabled;
    }
    ui.add_enabled_ui(settings.log_enabled, |ui| {
        let levels = [
            (LogLevel::Error, &*texts.level_error),
            (LogLevel::Warning, &*texts.level_warning),
            (LogLevel::Info, &*texts.level_info),
            (LogLevel::Debug, &*texts.level_debug),
        ];
        let (name, help) = (&texts.log_level, &texts.log_level_help);
        if let Some(level) = choices(ui, name, help, settings.log_level, levels) {
            settings.log_level = level;
        }
    });
    let labels = LOG_DAYS.map(|days| format!("{days} {}", texts.days));
    let days = LOG_DAYS.into_iter().zip(labels.iter().map(String::as_str));
    let (name, help) = (&texts.log_days, &texts.log_days_help);
    let clicked = choices(ui, name, help, settings.log_days.get(), days);
    if let Some(days) = clicked.and_then(NonZeroU16::new) {
        settings.log_days = days;
    }
    let mut request = None;
    row(ui, &texts.log_folder, &texts.log_folder_help, |ui| {
        // RG-41 : sans dossier modifiable, il n'y a pas de journal.
        let enabled = folder.writable_root().is_some();
        let button = Button::new(&texts.open_folder);
        if ui.add_enabled(enabled, button).clicked() {
            request = Some(Request::OpenLogs);
        }
    });

    // RG-49, RG-50 : chercher ne fait qu'annoncer, installer demande un second clic.
    section(ui, &texts.updates);
    let when = [(false, &*texts.never), (true, &*texts.at_startup)];
    let (name, help) = (&texts.auto_update, &texts.auto_update_help);
    if let Some(auto_update) = choices(ui, name, help, settings.auto_update, when) {
        settings.auto_update = auto_update;
    }
    let status = match updates {
        State::Idle => texts.check_update_help.clone(),
        State::Checking => texts.checking.clone(),
        State::UpToDate => texts.up_to_date.clone(),
        State::Available(version) => with_version(&texts.available, version),
        State::Downloading(version) => with_version(&texts.downloading, version),
        State::Failed(failure) => language.texts().update_failures.of(failure).to_owned(),
    };
    row(ui, &texts.check_update, &status, |ui| {
        let (label, enabled, wanted) = match updates {
            // RG-41 : sans dossier modifiable, rien ne peut être installé.
            State::Available(_) | State::Downloading(_) => (
                &texts.install,
                matches!(updates, State::Available(_)) && folder.writable_root().is_some(),
                Request::InstallUpdate,
            ),
            _ => (
                &texts.check_now,
                updates != State::Checking,
                Request::CheckUpdate,
            ),
        };
        if ui.add_enabled(enabled, Button::new(label)).clicked() {
            request = Some(wanted);
        }
    });

    section(ui, &texts.about);
    row(ui, &texts.version, env!("CARGO_PKG_VERSION"), |_ui| {});
    if let Some(root) = folder.root() {
        let path = root.display().to_string();
        row(ui, &texts.app_folder, &path, |_ui| {});
    }
    request
}

fn section(ui: &mut Ui, title: &str) {
    ui.add_space(style::SECTION_SPACING);
    ui.label(RichText::new(title).size(style::SECTION_TITLE_SIZE));
}

/// Une ligne : le nom et l'aide à gauche, `content` à droite.
fn row(ui: &mut Ui, name: &str, help: &str, content: impl FnOnce(&mut Ui)) {
    Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(ui.visuals().window_stroke)
        .corner_radius(style::CARD_RADIUS)
        .inner_margin(ROW_PADDING)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(name);
                    ui.weak(help);
                });
                ui.with_layout(Layout::right_to_left(Align::Center), content);
            });
        });
}

/// Une ligne avec plusieurs choix. Rend celui qui est cliqué.
fn choices<'a, T: Copy + PartialEq>(
    ui: &mut Ui,
    name: &str,
    help: &str,
    current: T,
    choices: impl IntoIterator<Item = (T, &'a str), IntoIter: DoubleEndedIterator>,
) -> Option<T> {
    let mut clicked = None;
    row(ui, name, help, |ui| {
        // De droite à gauche : la liste est donc parcourue à l'envers.
        for (value, label) in choices.into_iter().rev() {
            let button = Button::selectable(value == current, label);
            if ui.add(button.frame_when_inactive(true)).clicked() {
                clicked = Some(value);
            }
        }
    });
    clicked
}
