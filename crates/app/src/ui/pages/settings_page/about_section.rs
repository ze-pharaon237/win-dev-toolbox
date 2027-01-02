//! La rubrique À propos : l'appli, ses dossiers, ses mises à jour (F-16, RG-742) et la réinitialisation des
//! réglages (F-99).

use eframe::egui::{Align, Button, Label, Layout, RichText, Ui, vec2};

use super::Request;
use crate::{
    APP_NAME,
    core::{
        i18n::{Language, with_version},
        settings::{OnUpdate, Settings, UpdateInterval},
        updates::State,
    },
    system::folder::{AppFolder, SESSION, SETTINGS_FILE},
    ui::{
        components::{
            buttons::text_button,
            settings::{
                setting_block, setting_card,
                setting_row::{list_with_default, on_off, row},
            },
        },
        style,
    },
};

/// La colonne des noms.
const NAME_WIDTH: f32 = 140.0;
/// Ce qu'un long chemin laisse à « Ouvrir ».
const BUTTON_ROOM: f32 = 90.0;

pub fn show(
    ui: &mut Ui,
    settings: &mut Settings,
    language: Language,
    folder: &AppFolder,
    updates: State,
) -> Option<Request> {
    let texts = &language.texts().settings;
    let mut request = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        fact(ui, &texts.application, APP_NAME.into(), |_ui| {});
        fact(
            ui,
            &texts.version,
            env!("CARGO_PKG_VERSION").into(),
            |_ui| {},
        );
        let Some(root) = folder.root() else { return };
        let path = |path: &std::path::Path| RichText::new(path.display().to_string()).monospace();
        fact(ui, &texts.app_folder, path(root), |ui| {
            if ui.button(&texts.open).clicked() {
                request = Some(Request::OpenAppFolder);
            }
        });
        let (settings_file, data) = (root.join(SETTINGS_FILE), root.join(SESSION));
        fact(ui, &texts.settings_file, path(&settings_file), |_ui| {});
        fact(ui, &texts.data, path(&data), |_ui| {});
    });
    ui.add_space(style::SECTION_SPACING);
    let asked = setting_block::show(ui, &texts.updates, |ui| {
        show_updates(ui, settings, language, folder, updates)
    });
    let is_reset = setting_block::show(ui, &texts.reset_block, |ui| show_reset(ui, language));
    let asked = asked.or(is_reset.then_some(Request::ResetSettings));
    request.or(asked)
}

/// Un nom en gris, sa valeur, puis `action`.
fn fact(ui: &mut Ui, name: &str, value: RichText, action: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        let height = ui.spacing().interact_size.y;
        let in_line = Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(vec2(NAME_WIDTH, height), in_line, |ui| {
            ui.set_min_width(NAME_WIDTH);
            ui.weak(name);
        });
        let room = ui.available_width() - BUTTON_ROOM;
        ui.allocate_ui_with_layout(vec2(room, height), in_line, |ui| {
            ui.add(Label::new(value).wrap());
        });
        action(ui);
    });
}

/// RG-749, RG-750 : chercher et télécharger ne font qu'annoncer, installer demande un clic.
fn show_updates(
    ui: &mut Ui,
    settings: &mut Settings,
    language: Language,
    folder: &AppFolder,
    updates: State,
) -> Option<Request> {
    let texts = &language.texts().settings;
    let status = match updates {
        State::Idle => None,
        State::Checking => Some(texts.checking.clone()),
        State::UpToDate => Some(texts.up_to_date.clone()),
        State::Available(version) => Some(with_version(&texts.available, version)),
        State::Downloading(version) => Some(with_version(&texts.downloading, version)),
        State::Ready(version, _) => Some(with_version(&texts.ready, version)),
        State::Failed(failure) => Some(language.texts().update_failures.of(failure).to_owned()),
    };
    match status {
        Some(status) => ui.label(RichText::new(status).family(style::bold())),
        None => ui.weak(&texts.check_update_help),
    };
    if let Some(date) = last_check(settings, language) {
        ui.weak(texts.last_check.replace("{date}", &date));
    }
    // RG-41 : sans dossier modifiable, rien ne peut être installé.
    let can_install = folder.writable_root().is_some();
    let (label, enabled, wanted) = match updates {
        State::Ready(..) => (&texts.install, can_install, Request::InstallUpdate),
        State::Available(_) | State::Downloading(_) => (
            &texts.download_and_install,
            can_install && matches!(updates, State::Available(_)),
            Request::InstallUpdate,
        ),
        _ => (
            &texts.check_now,
            updates != State::Checking,
            Request::CheckUpdate,
        ),
    };
    let button = ui.add_enabled(enabled, Button::new(label));
    let (name, help) = (&texts.auto_update, &texts.auto_update_help);
    if let Some(auto_update) = on_off(ui, name, help, settings.auto_update) {
        settings.auto_update = auto_update;
    }
    setting_card::show_under_switch(ui, settings.auto_update, |ui| {
        show_update_rows(ui, settings, language);
    });
    button.clicked().then_some(wanted)
}

/// RG-752 : le jour seul, si la recherche a été faite par une version plus ancienne de l'appli.
fn last_check(settings: &Settings, language: Language) -> Option<String> {
    let common = &language.texts().common;
    let day = settings.last_update_check?;
    let date = match settings.last_update_time {
        Some(time) => day.and_time(time).format(&common.date_format).to_string(),
        None => day.format(&common.day_format).to_string(),
    };
    Some(date)
}

/// RG-748, RG-749
fn show_update_rows(ui: &mut Ui, settings: &mut Settings, language: Language) {
    let texts = &language.texts().settings;
    let by_default = &language.texts().common.by_default;
    let intervals = UpdateInterval::ALL.map(|interval| {
        let name = match interval {
            UpdateInterval::OnlyAtStartup => &texts.only_at_startup,
            UpdateInterval::Hour => &texts.every_hour,
            UpdateInterval::SixHours => &texts.every_six_hours,
            UpdateInterval::Day => &texts.every_day,
        };
        (interval, name.clone())
    });
    let (name, help) = (&texts.update_interval, &texts.update_interval_help);
    let default = (UpdateInterval::default(), by_default.as_str());
    let current = settings.update_interval;
    if let Some(interval) = list_with_default(ui, name, help, current, &intervals, default) {
        settings.update_interval = interval;
    }

    let actions = [
        (OnUpdate::Tell, texts.only_tell.clone()),
        (OnUpdate::Download, texts.download_first.clone()),
    ];
    let (name, help) = (&texts.on_update, &texts.on_update_help);
    let default = (OnUpdate::default(), by_default.as_str());
    let current = settings.on_update;
    if let Some(action) = list_with_default(ui, name, help, current, &actions, default) {
        settings.on_update = action;
    }
}

/// RG-753 : rend vrai si le bouton est cliqué. La confirmation vient ensuite.
fn show_reset(ui: &mut Ui, language: Language) -> bool {
    let texts = &language.texts().settings;
    let mut is_clicked = false;
    row(ui, &texts.reset, &texts.reset_help, |ui| {
        let button = text_button::removal(ui, &*texts.reset_button);
        is_clicked = ui.add(button).clicked();
    });
    is_clicked
}
