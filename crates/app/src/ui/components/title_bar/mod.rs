//! La barre de titre de l'appli, avec un onglet par outil (F-01, ADR 0005).

use eframe::egui::{Frame, Id, Panel, Sense, Ui, Vec2, ViewportCommand};
use egui_phosphor::regular as icons;

use super::notifications::notification_bell;
use crate::{
    app::View,
    core::{i18n::Language, notifications::Notifications},
    tools::Tool,
};
use {
    title_bar_button::{BUTTON_WIDTH, HEIGHT, Mark, TitleBarButton, named_width},
    window_buttons::toggle_maximized,
};

mod memory_button;
pub mod title_bar_button;
pub mod window_buttons;

#[cfg(test)]
#[path = "title_bar_test.rs"]
mod title_bar_test;

/// RG-63 : largeur toujours laissée vide, pour attraper la fenêtre.
const DRAG_WIDTH: f32 = 100.0;
/// À droite : Mémoire, la cloche, Réglages, puis réduire, agrandir et fermer.
const RIGHT_BUTTONS: f32 = 6.0;

pub fn show(
    ui: &mut Ui,
    view: &mut View,
    tools: &mut [Box<dyn Tool>],
    notifications: &Notifications,
    language: Language,
) {
    let frame = Frame::new().fill(ui.visuals().window_fill);
    Panel::top("title_bar")
        .resizable(false)
        .exact_size(HEIGHT)
        .frame(frame)
        .show(ui, |ui| {
            // En premier : les boutons, ajoutés ensuite, passent devant.
            move_window(ui);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                content(ui, view, tools, notifications, language);
            });
        });
}

/// RG-64 : glisser la barre déplace la fenêtre, un double-clic l'agrandit ou la restaure.
fn move_window(ui: &mut Ui) {
    // Sans FOCUSABLE : la touche Tab ne s'arrête pas sur la zone vide.
    let sense = Sense::CLICK | Sense::DRAG;
    let bar = ui.interact(ui.max_rect(), Id::unique("title_bar_drag"), sense);
    if bar.double_clicked() {
        toggle_maximized(ui);
    } else if bar.drag_started() {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

fn content(
    ui: &mut Ui,
    view: &mut View,
    tools: &mut [Box<dyn Tool>],
    notifications: &Notifications,
    language: Language,
) {
    let texts = &language.texts().bar;

    // RG-27 : retour à l'accueil. Les outils gardent leur contenu.
    let home = TitleBarButton::new(icons::HOUSE, &texts.home).selected(*view == View::Home);
    if home.show(ui).clicked() {
        *view = View::Home;
    }

    // RG-62 : un onglet fixe par outil. RG-63 : sans assez de place, seul l'onglet affiché
    // garde son nom.
    let right = RIGHT_BUTTONS * BUTTON_WIDTH;
    let names: Vec<f32> = tools
        .iter()
        .map(|tool| named_width(ui, tool.name(language)))
        .collect();
    let all_named = all_names_fit(&names, ui.available_width() - right);
    for (index, tool) in tools.iter().enumerate() {
        let selected = *view == View::Tool(index);
        // RG-33 : même quand l'onglet est réduit à son icône.
        let name = tool.name(language);
        let (mark, label) = if tool.is_working() {
            (Some(Mark::Working), texts.working.replace("{name}", name))
        } else if notifications.has_unseen(index) {
            (Some(Mark::Unseen), texts.unseen.replace("{name}", name))
        } else {
            (None, name.to_owned())
        };
        let mut tab = TitleBarButton::new(tool.icon(), &label)
            .selected(selected)
            .marked(mark);
        if all_named || selected {
            tab = tab.with_name(name, names[index]);
        }
        if tab.show(ui).clicked() {
            *view = View::Tool(index);
        }
    }

    ui.add_space((ui.available_width() - right).max(0.0));
    memory_button::show(ui, tools, language);
    if let Some(tool) = notification_bell::show(ui, notifications, language) {
        *view = View::Tool(tool);
    }
    let settings =
        TitleBarButton::new(icons::GEAR_SIX, &texts.settings).selected(*view == View::Settings);
    if settings.show(ui).clicked() {
        *view = View::Settings;
    }
    window_buttons::show(ui, language);
}

/// RG-63 : vrai si tous les noms tiennent en laissant de quoi attraper la fenêtre.
fn all_names_fit(widths: &[f32], available: f32) -> bool {
    widths.iter().sum::<f32>() + DRAG_WIDTH <= available
}
