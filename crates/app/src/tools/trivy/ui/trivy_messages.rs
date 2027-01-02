//! Le volet « Messages de Trivy », fermé au départ (RG-251, RG-296).

use eframe::egui::{
    CollapsingHeader, CursorIcon, FontSelection, Frame, Id, ScrollArea, TextBuffer, TextEdit,
    TextStyle, Ui, style::ScrollStyle, text::LayoutJob,
};

use crate::{
    tools::trivy::{TrivyTool, texts::Texts},
    ui::components::selection::selection_scroll::{self, Axes},
};

const HEIGHT: f32 = 160.0;

pub fn id() -> Id {
    Id::unique("trivy_messages_text")
}

impl TrivyTool {
    /// Aussi après la fin du scan : ils disent pourquoi il a échoué.
    pub(super) fn show_messages(&self, ui: &mut Ui, texts: &Texts) {
        let Some(scan) = &self.followed else { return };
        let header = CollapsingHeader::new(&texts.messages).id_salt("trivy_messages");
        let shown = header.show(ui, |ui| {
            // Toujours visibles si le texte dépasse. Sinon, egui les cache sans la souris.
            ui.spacing_mut().scroll = ScrollStyle::solid();
            // Suit la dernière ligne, sauf si je remonte.
            let area = ScrollArea::both()
                .max_height(HEIGHT)
                .auto_shrink([false, true])
                .stick_to_bottom(true);
            let text = scan.live.progress.all_messages();
            area.show(ui, |ui| show_text(ui, &text));
        });
        let title = shown.header_response;
        title.on_hover_cursor(CursorIcon::PointingHand);
    }
}

/// Un seul champ, non modifiable : avec un texte par ligne, egui perdrait la sélection dès que son
/// début sort de l'écran.
fn show_text(ui: &mut Ui, mut text: &str) {
    let visible = ui.clip_rect();
    let font = FontSelection::from(TextStyle::Monospace).resolve(ui.style());
    let color = ui.visuals().text_color();
    // Une ligne trop longue n'est pas coupée : elle défile.
    let lay_out = |ui: &Ui, text: &str| {
        let job = LayoutJob::simple(text.to_owned(), font.clone(), color, f32::INFINITY);
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    let width = lay_out(ui, text).size().x.ceil().max(visible.width());
    let output = TextEdit::multiline(&mut text)
        .id(id())
        .frame(Frame::NONE)
        .desired_rows(1)
        .desired_width(width)
        .layouter(&mut |ui: &Ui, text: &dyn TextBuffer, _| lay_out(ui, text.as_str()))
        .show(ui);
    let response = output.response.response;
    selection_scroll::follow_selection(ui, &response, visible, Axes::Both);
}
