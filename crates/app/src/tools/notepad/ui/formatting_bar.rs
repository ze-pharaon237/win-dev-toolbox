//! La barre de mise en forme (RG-329, RG-332, RG-399, RG-400), avec l'aide des syntaxes à droite.

use eframe::egui::{
    Align, Button, Layout, Stroke, Ui, Vec2, WidgetInfo, accesskit::Role,
    containers::menu::MenuButton, text::LayoutJob, vec2,
};
use egui_phosphor::regular as icons;

use super::{actions::Action, formatted_text, syntax_help};
use crate::tools::notepad::{
    domain::{
        settings::NotepadSettings,
        style::{Formatting, Highlight, Size, Style, TextColor},
    },
    texts::Texts,
};

/// RG-392 : la plus petite zone à cliquer.
pub const LEAST_BUTTON: Vec2 = vec2(28.0, 28.0);
pub const LEAST_ARROW: Vec2 = vec2(24.0, 28.0);
/// RG-400
const CODE_LETTERS: &str = "`a`";
const SIZE_WIDTH: f32 = 84.0;
const GROUP_SPACING: f32 = 12.0;

/// `here` : la mise en forme de l'endroit où est le curseur (RG-332).
pub fn show(
    ui: &mut Ui,
    texts: &Texts,
    here: Style,
    settings: &NotepadSettings,
    actions: &mut Vec<Action>,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        show_sizes(ui, texts, here, actions);
        ui.add_space(GROUP_SPACING);
        for (formatting, letters, name) in [
            (Formatting::Bold, &*texts.bold_letter, &texts.bold),
            (Formatting::Italic, &texts.italic_letter, &texts.italic),
            (
                Formatting::Underline,
                &texts.underline_letter,
                &texts.underline,
            ),
            (Formatting::Strike, &texts.strike_letter, &texts.strike),
            (Formatting::Code, CODE_LETTERS, &texts.code),
        ] {
            let look = formatting.put(Style::default());
            if button(ui, letters, look, name, formatting.is_in(here)) {
                actions.push(Action::Toggle(formatting));
            }
        }
        ui.add_space(GROUP_SPACING);
        show_colors(ui, texts, here, settings.last_color, actions);
        ui.add_space(GROUP_SPACING);
        show_highlights(ui, texts, here, settings.last_highlight, actions);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            syntax_help::show(ui, texts);
        });
    });
}

/// Des lettres qui montrent leur propre mise en forme. Un cadre dit qu'elle est active : une couleur
/// de fond gênerait la lecture d'une lettre rouge.
fn button(ui: &mut Ui, letters: &str, look: Style, name: &str, is_on: bool) -> bool {
    let text = formatted(ui, letters, look);
    let mut button = Button::new(text).min_size(LEAST_BUTTON);
    if is_on {
        let visuals = ui.visuals();
        let edge = Stroke::new(1.5, visuals.selection.bg_fill);
        button = button.fill(visuals.faint_bg_color).stroke(edge);
    }
    let response = ui.add(button);
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_on, name));
    response.on_hover_text(name).clicked()
}

pub fn formatted(ui: &Ui, text: &str, look: Style) -> LayoutJob {
    LayoutJob::single_section(text.to_owned(), formatted_text::format(ui.visuals(), look))
}

/// RG-331
fn show_sizes(ui: &mut Ui, texts: &Texts, here: Style, actions: &mut Vec<Action>) {
    let current = format!("{} {}", texts.size_name(here.size), icons::CARET_DOWN);
    let button = Button::new(&current).min_size(vec2(SIZE_WIDTH, LEAST_BUTTON.y));
    let (response, _) = MenuButton::from_button(button).ui(ui, |ui| {
        for size in Size::ALL {
            let look = Formatting::Size(size);
            if item(ui, texts.size_name(size), look, here) {
                actions.push(Action::Put(look));
            }
        }
    });
    let name = format!("{} : {}", texts.size, texts.size_name(here.size));
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
    response.on_hover_text(&texts.size);
}

/// RG-387, RG-388 : le bouton refait le dernier choix, la flèche ouvre le menu.
fn show_colors(
    ui: &mut Ui,
    texts: &Texts,
    here: Style,
    last: TextColor,
    actions: &mut Vec<Action>,
) {
    let look = Formatting::Color(Some(last));
    let name = format!("{} : {}", texts.color, texts.color_name(last));
    if button(ui, "A", look.put(Style::default()), &name, look.is_in(here)) {
        actions.push(Action::Toggle(look));
    }
    show_menu(ui, &texts.choose_color, |ui| {
        if item(ui, &texts.no_color, Formatting::Color(None), here) {
            actions.push(Action::Put(Formatting::Color(None)));
        }
        for color in TextColor::ALL {
            let look = Formatting::Color(Some(color));
            if item(ui, texts.color_name(color), look, here) {
                actions.push(Action::ChooseColor(color));
            }
        }
    });
}

fn show_highlights(
    ui: &mut Ui,
    texts: &Texts,
    here: Style,
    last: Highlight,
    actions: &mut Vec<Action>,
) {
    let look = Formatting::Highlight(Some(last));
    let name = format!("{} : {}", texts.highlight, texts.highlight_name(last));
    if button(
        ui,
        "ab",
        look.put(Style::default()),
        &name,
        look.is_in(here),
    ) {
        actions.push(Action::Toggle(look));
    }
    show_menu(ui, &texts.choose_highlight, |ui| {
        if item(ui, &texts.no_highlight, Formatting::Highlight(None), here) {
            actions.push(Action::Put(Formatting::Highlight(None)));
        }
        for highlight in Highlight::ALL {
            let look = Formatting::Highlight(Some(highlight));
            if item(ui, texts.highlight_name(highlight), look, here) {
                actions.push(Action::ChooseHighlight(highlight));
            }
        }
    });
}

fn show_menu(ui: &mut Ui, name: &str, content: impl FnOnce(&mut Ui)) {
    let arrow = Button::new(icons::CARET_DOWN).min_size(LEAST_ARROW);
    let (response, _) = MenuButton::from_button(arrow).ui(ui, content);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    response.on_hover_text(name);
}

/// Une ligne de menu, dans sa propre mise en forme. Rend vrai si elle est choisie.
fn item(ui: &mut Ui, name: &str, formatting: Formatting, here: Style) -> bool {
    let is_current = formatting.is_in(here);
    let mark = if is_current { icons::CHECK } else { " " };
    let mut text = formatted(ui, name, formatting.put(Style::default()));
    let plain = formatted_text::format(ui.visuals(), Style::default());
    text.append(&format!("  {mark}"), 0.0, plain);
    let response = ui.add(Button::new(text));
    response.widget_info(|| WidgetInfo::selected(Role::MenuItem, true, is_current, name));
    let is_chosen = response.clicked();
    if is_chosen {
        ui.close();
    }
    is_chosen
}
