//! Le nom de la valeur, sur la ligne de titre de « Chiffré » (RG-192, RG-721).

use eframe::egui::{Align, Id, Layout, RichText, Sense, StrokeKind, Ui, UiBuilder, vec2};

use crate::{
    tools::ansible_vault::{
        VaultTool, domain::vault::reading::SHORT_TEXT_LIMIT, texts::Texts, ui::actions::Action,
    },
    ui::components::{
        text_field::{Options, line_height, one_line},
        top_bar,
    },
};

/// Le champ rétrécit si la place manque.
const MOST_WIDTH: f32 = 240.0;
const LEAST_WIDTH: f32 = 60.0;
const PADDING: f32 = 8.0;
const RADIUS: u8 = 6;

pub(in crate::tools::ansible_vault::ui) fn id() -> Id {
    Id::unique("vault_name")
}

impl VaultTool {
    pub(super) fn show_value_name(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        // Sans vault lisible, il n'y a rien à nommer.
        let is_enabled = !self.has_unreadable_vault();
        ui.add_enabled_ui(is_enabled, |ui| {
            let size = vec2(
                ui.available_width().clamp(LEAST_WIDTH, MOST_WIDTH),
                line_height(ui),
            );
            let (area, _) = ui.allocate_exact_size(size, Sense::hover());
            let visuals = ui.visuals();
            let (fill, edge) = (visuals.extreme_bg_color, visuals.widgets.active.bg_stroke);
            ui.painter().rect_filled(area, RADIUS, fill);
            if ui.memory(|memory| memory.has_focus(id())) {
                ui.painter()
                    .rect_stroke(area, RADIUS, edge, StrokeKind::Inside);
            }
            let inside = UiBuilder::new()
                .max_rect(area.shrink2(vec2(PADDING, 0.0)))
                .layout(Layout::left_to_right(Align::Center));
            let ui = &mut ui.new_child(inside);
            ui.spacing_mut().item_spacing.x = 0.0;
            let name = &texts.value_name;
            let title = ui.label(RichText::new(name).small().weak()).id;
            let options = Options {
                is_single_line: true,
                ..Options::new(id(), title, name, texts.fields(), SHORT_TEXT_LIMIT)
            };
            let width = ui.available_width();
            let change = top_bar::field(ui, |ui| {
                let mut place = one_line(ui, width);
                self.name.show(&mut place, &options)
            });
            actions.extend(change.map(Action::Followed));
        });
    }
}
