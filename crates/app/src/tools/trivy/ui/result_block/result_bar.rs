//! La barre d'un résultat ouvert : « Retour », où est ce fichier et ses actions, puis le filtre, la
//! recherche et l'export (RG-515, RG-553).

use eframe::egui::{
    Align, Button, FontId, Frame, Id, Key, Label, Layout, Margin, Modifiers, Popup, RichText,
    TextEdit, TextStyle, Ui, WidgetInfo,
    accesskit::Role,
    text::{LayoutJob, TextFormat},
    vec2,
};
use egui_phosphor::regular as icons;

use super::{OpenedResult, library_list::LibraryList, severity_filter};
use crate::{
    tools::trivy::{domain::results::report::Report, texts::Texts, ui::actions::Action},
    ui::{components::buttons::text_button, style},
};

/// Autour du tag.
const TAG_MARGIN: f32 = 6.0;
/// La largeur du champ de recherche.
const LEAST_SEARCH: f32 = 130.0;
const MOST_SEARCH: f32 = 220.0;
const MAX_SEARCH: usize = 200;

impl OpenedResult {
    /// RG-515 : « Retour », où est ce fichier, son tag, puis ses deux actions.
    pub(super) fn show_title(
        &self,
        ui: &mut Ui,
        texts: &Texts,
        can_change: bool,
        has_copy: bool,
        actions: &mut Vec<Action>,
    ) {
        ui.horizontal(|ui| {
            let back = format!("{} {}", icons::ARROW_LEFT, texts.back);
            if ui.button(back).clicked() {
                actions.push(Action::CloseResult);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // De droite à gauche.
                let buttons = [
                    (
                        icons::DOWNLOAD_SIMPLE,
                        [&texts.common().update, &texts.update],
                        can_change,
                        Action::Update(vec![self.id]),
                    ),
                    (
                        icons::ARROWS_CLOCKWISE,
                        [&texts.rescan_short, &texts.rescan],
                        can_change && has_copy,
                        Action::Rescan(vec![self.id]),
                    ),
                ];
                for (icon, [text, help], is_enabled, action) in buttons {
                    let button = Button::new(format!("{icon} {text}"));
                    let button = ui.add_enabled(is_enabled, button).on_hover_text(help);
                    if button.clicked() {
                        actions.push(action);
                    }
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    self.show_place(ui);
                });
            });
        });
    }

    fn show_place(&self, ui: &mut Ui) {
        let visuals = ui.visuals();
        let (strong, weak) = (visuals.text_color(), visuals.weak_text_color());
        let font = TextStyle::Small.resolve(ui.style());
        let tag = ui.painter().layout_no_wrap(self.tag.clone(), font, weak);
        let tag_width = tag.size().x + 2.0 * TAG_MARGIN + ui.spacing().item_spacing.x;

        let mut place = LayoutJob::default();
        let format = |family, color| TextFormat {
            font_id: FontId::new(style::SECTION_TITLE_SIZE, family),
            color,
            ..TextFormat::default()
        };
        let folders = format!("{} / ", self.folders.join(" / "));
        let normal = FontId::default().family;
        place.append(&folders, 0.0, format(normal, weak));
        place.append(&self.file, 0.0, format(style::bold(), strong));
        // Trop long, c'est le chemin qui est coupé, jamais le tag.
        let room = (ui.available_width() - tag_width).max(0.0);
        let height = ui.spacing().interact_size.y;
        let layout = Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(vec2(room, height), layout, |ui| {
            ui.add(Label::new(place).truncate());
        });
        Frame::new()
            .stroke(ui.visuals().window_stroke)
            .corner_radius(4)
            .inner_margin(Margin::symmetric(TAG_MARGIN as i8, 1))
            .show(ui, |ui| ui.label(RichText::new(&self.tag).weak().small()));
    }
}

/// Le filtre, puis la recherche et les boutons à droite, ou en dessous si la place manque (RG-515). Rend
/// vrai si l'export est demandé.
pub fn show_tools(
    ui: &mut Ui,
    texts: &Texts,
    report: &Report,
    list: &mut LibraryList,
    can_export: bool,
) -> bool {
    // Avant l'affichage : une lettre de plus ne doit pas arriver dans le champ.
    let wants_search = ui.is_enabled()
        && !Popup::is_any_open(ui.ctx())
        && ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::F));
    if wants_search {
        ui.memory_mut(|memory| memory.request_focus(search_id()));
    }
    let summary = report.summary();
    let export = format!("{} {}", icons::EXPORT, texts.export);
    // Le plus large des deux noms : le reste de la barre ne bouge pas en repliant.
    let folds = [&texts.fold_all, &texts.unfold_all].map(|text| text_button::width(ui, text));
    let right = folds[0].max(folds[1]) + text_button::width(ui, &export);
    let filter = severity_filter::width(ui, texts, &summary);
    let is_one_line = filter + right + LEAST_SEARCH <= ui.available_width();
    let mut is_asked = false;
    ui.horizontal(|ui| {
        // À gauche d'abord : un clic sur une gravité compte pour la suite.
        if let Some(severity) = severity_filter::show(ui, texts, &summary, &list.filter) {
            list.toggle(ui, severity);
            ui.ctx().request_repaint();
        }
        if is_one_line {
            is_asked = show_list_tools(ui, texts, list, can_export, &export);
        }
    });
    if !is_one_line {
        ui.horizontal(|ui| is_asked = show_list_tools(ui, texts, list, can_export, &export));
    }
    is_asked
}

/// La recherche, « Tout replier » et l'export, contre le bord droit.
fn show_list_tools(
    ui: &mut Ui,
    texts: &Texts,
    list: &mut LibraryList,
    can_export: bool,
    export: &str,
) -> bool {
    let layout = Layout::right_to_left(Align::Center);
    ui.with_layout(layout, |ui| {
        let has_shown = list.has_shown();
        let button = ui.add_enabled(can_export && has_shown, Button::new(export));
        let is_asked = button.clicked();
        let are_folded = has_shown && list.are_all_folded();
        let text = if are_folded {
            &texts.unfold_all
        } else {
            &texts.fold_all
        };
        if ui.add_enabled(has_shown, Button::new(text)).clicked() {
            list.fold_all(ui, !are_folded);
        }
        // RG-553
        let field = TextEdit::singleline(&mut list.searched)
            .id(search_id())
            .hint_text(&texts.search)
            .char_limit(MAX_SEARCH)
            .desired_width(ui.available_width().min(MOST_SEARCH));
        let field = ui.add(field);
        field.widget_info(|| WidgetInfo::labeled(Role::SearchInput, true, &texts.search));
        is_asked
    })
    .inner
}

fn search_id() -> Id {
    Id::unique("trivy_search")
}
