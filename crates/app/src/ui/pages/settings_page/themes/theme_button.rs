//! Le bouton d'un thème dans la liste : simple pour un natif, avec un menu pour un personnalisé (RG-598).

use eframe::egui::{
    Button, Popup, RichText, TextStyle, Ui, WidgetInfo, accesskit::Role as WidgetRole, vec2,
};
use egui_phosphor::regular as icons;

use crate::ui::components::buttons::text_button;
use crate::{
    core::{
        i18n::{Language, SettingsTexts},
        themes::{CustomTheme, NativeTheme},
    },
    ui::components::buttons::split_button::SplitButton,
};

const ARROW_WIDTH: f32 = 26.0;

/// Ce que je demande sur un thème personnalisé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeAction {
    Activate,
    Rename,
    Delete,
}

pub fn native_name(theme: NativeTheme, texts: &SettingsTexts) -> &str {
    match theme {
        NativeTheme::Light => &texts.light,
        NativeTheme::Dark => &texts.dark,
        NativeTheme::Dark2 => &texts.dark_2,
    }
}

/// Rend vrai pour l'activer.
pub fn show_native(
    ui: &mut Ui,
    theme: NativeTheme,
    is_active: bool,
    texts: &SettingsTexts,
) -> bool {
    let name = native_name(theme, texts);
    let icon = match theme {
        NativeTheme::Light => icons::SUN,
        NativeTheme::Dark | NativeTheme::Dark2 => icons::MOON,
    };
    let button = Button::selectable(is_active, format!("{icon} {name}"));
    let response = ui.add(button.frame_when_inactive(true));
    // Le lecteur d'écran ne sait pas lire l'icône.
    response.widget_info(|| WidgetInfo::selected(WidgetRole::Button, true, is_active, name));
    response.clicked()
}

pub fn show_custom(
    ui: &mut Ui,
    theme: &CustomTheme,
    is_active: bool,
    can_save: bool,
    language: Language,
) -> Option<ThemeAction> {
    let texts = language.texts();
    let name = format!("{} {}", icons::PALETTE, theme.name);
    let padding = ui.spacing().button_padding.x;
    let font = TextStyle::Button.resolve(ui.style());
    let color = ui.visuals().text_color();
    let text = ui.painter().layout_no_wrap(name.clone(), font, color);
    // Les deux zones passent ensemble à la ligne.
    if text.size().x + 2.0 * padding + ARROW_WIDTH > ui.available_size_before_wrap().x {
        ui.end_row();
    }
    let mut text = RichText::new(name);
    if is_active {
        text = text.color(ui.visuals().selection.stroke.color);
    }
    let button = SplitButton {
        text: text.into(),
        is_on: is_active,
        is_framed: true,
        are_enabled: [true, true],
        least: vec2(0.0, ui.spacing().interact_size.y),
        arrow_width: ARROW_WIDTH,
        padding,
    };
    let [main, arrow] = button.show(ui);
    main.widget_info(|| WidgetInfo::selected(WidgetRole::Button, true, is_active, &theme.name));
    let options = texts.themes.options.replace("{name}", &theme.name);
    arrow.widget_info(|| WidgetInfo::labeled(WidgetRole::Button, true, &options));

    let mut action = None;
    Popup::menu(&arrow).show(|ui| {
        let read_only = (!can_save).then_some(&*texts.themes.read_only);
        // RG-599
        let is_kept = is_active.then_some(&*texts.themes.delete_active);
        for (each, name, problem) in [
            (ThemeAction::Rename, &texts.common.rename, read_only),
            (
                ThemeAction::Delete,
                &texts.common.delete,
                read_only.or(is_kept),
            ),
        ] {
            let mut response = {
                let button = match each {
                    ThemeAction::Delete => text_button::removal(ui, name),
                    _ => Button::new(name),
                };
                ui.add_enabled(problem.is_none(), button)
            };
            if let Some(problem) = problem {
                response = response.on_disabled_hover_text(problem);
            }
            if response.clicked() {
                action = Some(each);
            }
        }
    });
    // RG-595 : c'est ce qui distingue deux thèmes du même nom.
    let main = main.on_hover_text(format!("{}.toml", theme.id));
    if main.clicked() {
        action = Some(ThemeAction::Activate);
    }
    action
}
