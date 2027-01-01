//! Le choix du thème, dans Apparence : les natifs, les personnalisés, puis « + » (RG-596).

use eframe::egui::{
    Align, Button, Layout, Margin, Theme, Ui, WidgetInfo, accesskit::Role as WidgetRole,
};
use egui_phosphor::regular as icons;

use super::{
    ThemeDialog, ThemeEditing, file_buttons,
    theme_button::{self, ThemeAction},
    theme_dialogs,
};
use crate::{
    core::{
        i18n::Language,
        settings::Settings,
        themes::{CustomTheme, NativeTheme, Rubric},
    },
    ui::components::{card, messages::message},
};

const PADDING: Margin = Margin::symmetric(16, 12);

/// `rubrics` : toutes celles qui ont des couleurs, pour l'export (RG-600).
pub fn show(
    ui: &mut Ui,
    editing: &mut ThemeEditing,
    settings: &mut Settings,
    rubrics: &[Rubric<'_>],
    language: Language,
) {
    let texts = language.texts();
    editing.follow_files(ui.ctx(), &texts.themes);
    editing.files.show_message(ui.ctx());
    let chosen = settings.custom_theme.as_deref();
    let custom = chosen.and_then(|id| editing.themes.get(id)).cloned();
    // Sans choix de ma part, c'est le thème de Windows, donc celui qui est affiché.
    let native = settings.native_theme().unwrap_or(match ui.ctx().theme() {
        Theme::Light => NativeTheme::Light,
        Theme::Dark => NativeTheme::Dark,
    });
    let mut wants_reload = false;
    card::frame(ui).inner_margin(PADDING).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(&texts.settings.theme);
                ui.weak(&texts.settings.theme_help);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                wants_reload =
                    file_buttons::show(ui, editing, custom.as_ref(), rubrics, &texts.themes);
            });
        });
        ui.horizontal_wrapped(|ui| {
            for theme in NativeTheme::ALL {
                let is_active = custom.is_none() && native == theme;
                if theme_button::show_native(ui, theme, is_active, &texts.settings) {
                    settings.choose_native_theme(theme);
                }
            }
            show_customs(ui, editing, settings, custom.as_ref(), language);
            show_create(ui, editing, language);
        });
        let unreadable = editing.themes.unreadable();
        if !unreadable.is_empty() {
            let text = &texts.themes.unreadable;
            message::warning(ui, &text.replace("{files}", &unreadable.join(", ")));
        }
        if let Some(problem) = &editing.files.problem {
            message::error(ui, &problem.text(&texts.themes));
        }
    });

    let copied = match custom {
        Some(theme) => (theme.base, theme.colors),
        None => (native.base(), native.colors()),
    };
    let copied = (copied.0, &*copied.1);
    if let Some((id, base)) = theme_dialogs::show(ui.ctx(), editing, copied, language) {
        settings.choose_custom_theme(id, base);
    }
    if wants_reload {
        editing.reload();
        // RG-610 : le fichier du thème actif n'est plus là, ou n'est plus lisible.
        let chosen = settings.custom_theme.as_deref();
        if chosen.is_some_and(|id| editing.themes.get(id).is_none()) {
            settings.follow_windows_theme();
            editing.is_active_lost = true;
        }
    }
}

fn show_customs(
    ui: &mut Ui,
    editing: &mut ThemeEditing,
    settings: &mut Settings,
    active: Option<&CustomTheme>,
    language: Language,
) {
    let can_save = editing.themes.can_save();
    let mut asked = None;
    for theme in editing.themes.list() {
        let is_active = active.is_some_and(|it| it.id == theme.id);
        let action = theme_button::show_custom(ui, theme, is_active, can_save, language);
        asked = asked.or(action.map(|action| (action, theme)));
    }
    let Some((action, theme)) = asked else {
        return;
    };
    let id = theme.id.clone();
    match action {
        ThemeAction::Activate => settings.choose_custom_theme(id, theme.base),
        ThemeAction::Rename => {
            let name = theme.name.clone();
            editing.dialog = Some(ThemeDialog::Rename { id, name });
        }
        ThemeAction::Delete => editing.dialog = Some(ThemeDialog::Delete { id }),
    }
}

/// « + »
fn show_create(ui: &mut Ui, editing: &mut ThemeEditing, language: Language) {
    let texts = &language.texts().themes;
    let can_save = editing.themes.can_save();
    let create = ui.add_enabled(can_save, Button::new(icons::PLUS));
    create.widget_info(|| WidgetInfo::labeled(WidgetRole::Button, can_save, &texts.create_title));
    let create = create
        .on_hover_text(&texts.create_title)
        .on_disabled_hover_text(&texts.read_only);
    if create.clicked() {
        let name = String::new();
        editing.dialog = Some(ThemeDialog::New { name });
    }
}
