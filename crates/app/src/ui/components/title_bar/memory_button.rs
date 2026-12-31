//! Le bouton « Mémoire » de la barre de titre et son panneau : voir et vider ce que les outils gardent en
//! mémoire (RG-620 à RG-625).

use eframe::egui::{
    Align, Button, Label, Layout, Popup, PopupCloseBehavior, RichText, ScrollArea, Ui, WidgetInfo,
    accesskit::Role,
};
use egui_phosphor::regular as icons;

use super::title_bar_button::TitleBarButton;
use crate::{
    core::{i18n::Language, kept_data::KeptData},
    system::freed_memory,
    tools::Tool,
    ui::style,
};

const WIDTH: f32 = 340.0;
const MAX_HEIGHT: f32 = 360.0;

pub fn show(ui: &mut Ui, tools: &mut [Box<dyn Tool>], language: Language) {
    let button = TitleBarButton::new(icons::MEMORY, &language.texts().memory.help).show(ui);
    let asked = Popup::from_toggle_button_response(&button)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        // RG-624 : rien n'est calculé tant que le panneau est fermé.
        .show(|ui| content(ui, tools, language));
    let asked = asked.map(|panel| panel.inner).unwrap_or_default();
    if asked.is_empty() {
        return;
    }
    for (tool, key) in asked {
        tools[tool].forget(key);
    }
    // RG-635
    freed_memory::give_back();
    // Les tailles affichées sont celles d'avant.
    ui.ctx().request_repaint();
}

/// Rend ce qu'il faut vider, et dans quel outil.
fn content(ui: &mut Ui, tools: &[Box<dyn Tool>], language: Language) -> Vec<(usize, &'static str)> {
    let texts = &language.texts().memory;
    let size = |bytes| language.texts().fields.size(bytes);
    let rows: Vec<(usize, KeptData)> = tools
        .iter()
        .enumerate()
        .flat_map(|(index, tool)| {
            let data = tool.kept_data(language).into_iter();
            data.map(move |data| (index, data))
        })
        .filter(|(_, data)| data.bytes > 0)
        .collect();
    let mut asked = Vec::new();

    ui.set_width(WIDTH);
    ui.horizontal(|ui| {
        ui.label(RichText::new(&texts.title).size(style::SECTION_TITLE_SIZE));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let clear_all = Button::new(&texts.clear_all);
            if ui.add_enabled(!rows.is_empty(), clear_all).clicked() {
                asked.extend(rows.iter().map(|(tool, data)| (*tool, data.key)));
            }
            ui.weak(size(rows.iter().map(|(_, data)| data.bytes).sum()));
        });
    });
    if rows.is_empty() {
        ui.weak(&texts.none);
    }
    let area = ScrollArea::vertical().max_height(MAX_HEIGHT);
    area.show(ui, |ui| {
        let mut shown_tool = None;
        for (tool, data) in &rows {
            let tool_name = tools[*tool].name(language);
            if shown_tool.replace(*tool) != Some(*tool) {
                ui.separator();
                ui.strong(tool_name);
            }
            ui.horizontal(|ui| {
                ui.label(data.name);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let clear = ui.button(&texts.clear);
                    // Plusieurs lignes ont le même bouton : un lecteur d'écran les distingue.
                    let name = texts.clear_one.replace("{tool}", tool_name);
                    let name = name.replace("{name}", data.name);
                    clear.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
                    if clear.clicked() {
                        asked.push((*tool, data.key));
                    }
                    ui.weak(size(data.bytes));
                });
            });
            ui.add(Label::new(RichText::new(data.loss).weak()).wrap());
        }
    });
    asked
}
