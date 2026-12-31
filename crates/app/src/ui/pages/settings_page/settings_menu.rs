//! Le menu à gauche des Réglages, une rubrique par ligne (ADR 0052, RG-490 à RG-493).

use eframe::egui::{Frame, Margin, Panel, RichText, ScrollArea, Ui};

use super::Section;
use crate::{
    core::i18n::Language,
    tools::Tool,
    ui::{
        components::list_row::{self, ListRow},
        style,
    },
};

const WIDTH: f32 = 190.0;
const MARGIN: Margin = Margin::symmetric(8, 16);
const ROW_GAP: f32 = 2.0;

/// À appeler avant la page, qui prend la place restante. RG-492 : il ne défile pas avec elle.
pub fn show(ui: &mut Ui, section: &mut Section, tools: &[Box<dyn Tool>], language: Language) {
    let frame = Frame::new()
        .fill(ui.visuals().panel_fill)
        .inner_margin(MARGIN);
    Panel::left("settings_menu")
        .resizable(false)
        .exact_size(WIDTH)
        .frame(frame)
        .show(ui, |ui| {
            // Avec beaucoup d'outils, ou sous une pile de messages, le menu défile aussi.
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = ROW_GAP;
                rows(ui, section, tools, language);
            });
        });
}

/// RG-491 : les réglages de l'appli, puis ceux des outils.
fn rows(ui: &mut Ui, section: &mut Section, tools: &[Box<dyn Tool>], language: Language) {
    for choice in Section::APP {
        row(ui, section, choice, tools, language);
    }
    // RG-18 : le menu ne connaît aucun outil en particulier.
    let mut has_title = false;
    for (index, tool) in tools.iter().enumerate() {
        if !tool.has_settings_group() {
            continue;
        }
        if !has_title {
            has_title = true;
            ui.add_space(style::SECTION_SPACING);
            let title = &language.texts().settings.tools;
            ui.horizontal(|ui| {
                ui.add_space(list_row::PADDING.x);
                ui.label(RichText::new(title).small().weak());
            });
        }
        row(ui, section, Section::Tool(index), tools, language);
    }
}

fn row(
    ui: &mut Ui,
    section: &mut Section,
    choice: Section,
    tools: &[Box<dyn Tool>],
    language: Language,
) {
    // RG-493
    let row = ListRow {
        name: choice.name(tools, language),
        details: "",
        is_current: *section == choice,
        is_pinned: false,
        icon: None,
    };
    if row.show(ui).clicked() {
        *section = choice;
    }
}
