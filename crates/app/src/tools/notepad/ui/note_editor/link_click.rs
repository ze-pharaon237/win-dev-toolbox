//! Un lien sous la souris : son adresse au survol, et copié par un clic (RG-349, RG-423). L'appli n'ouvre
//! jamais le navigateur (RG-12).

use eframe::egui::{CursorIcon, PointerButton, Pos2, Response, Ui};

use super::{Frame, NoteEditor, NoteRequest, line_buttons::LineButtons, scroll::Shown};
use crate::tools::notepad::domain::{editing::Editing, text::line::Address};

/// Le lien qui est sous la souris.
#[derive(Clone)]
pub struct ClickedLink {
    pub address: Address,
    pub text: String,
}

impl NoteEditor {
    pub(super) fn handle_links(
        &mut self,
        ui: &Ui,
        response: &Response,
        frame: &Frame<'_>,
        shown: &[Shown],
        buttons: &LineButtons,
        editing: &Editing,
    ) {
        let is_right_click = response.secondary_clicked();
        if is_right_click {
            self.menu_link = None;
        }
        let Some(pointer) = ui.input(|input| input.pointer.latest_pos()) else {
            return;
        };
        let is_over = response.contains_pointer()
            && self.held_move.is_none()
            && !buttons.contains(pointer)
            && !ui.input(|input| input.pointer.is_decidedly_dragging());
        if !is_over {
            return;
        }
        let Some(link) = self.link_under(frame, shown, pointer, editing) else {
            return;
        };
        if is_right_click {
            self.menu_link = Some(link);
            return;
        }
        ui.set_cursor_icon(CursorIcon::PointingHand);
        // `Maj` + clic étend la sélection. Tirer la souris n'est pas un clic : rien n'est copié.
        let has_shift = ui.input(|input| input.modifiers.shift);
        if response.clicked_by(PointerButton::Primary) && !has_shift {
            ui.copy_text(link.address.to_string());
            self.request = Some(NoteRequest::LinkCopied);
        }
        response.clone().on_hover_text_at_pointer(&*link.address);
    }

    /// Celui du caractère qui est exactement sous la souris, pas celui du bout de ligne le plus proche.
    fn link_under(
        &self,
        frame: &Frame<'_>,
        shown: &[Shown],
        pointer: Pos2,
        editing: &Editing,
    ) -> Option<ClickedLink> {
        let position = (pointer - frame.text.min).to_pos2();
        let piece = shown.iter().find(|shown| {
            let place = shown.galley.rect.translate(shown.text);
            place.contains(position)
        })?;
        let position = position - piece.text;
        let mut letters = 0;
        for row in &piece.galley.rows {
            let inside = position - row.pos.to_vec2();
            let mut glyphs = row.glyphs.iter();
            // Les lettres sont calées sur les pixels : un écart entre deux d'entre elles est à la suivante.
            if row.rect().contains(position)
                && let Some(at) = glyphs.position(|glyph| inside.x <= glyph.logical_rect().right())
            {
                let text = self.layout.text(piece.piece);
                let (at, _) = text.char_indices().nth(letters + at)?;
                let place = self.layout.place(piece.piece, at);
                let line = editing.text().line(place.line);
                let (range, address) = line.link_at(place.at)?;
                return Some(ClickedLink {
                    address: address.clone(),
                    text: line.text()[range].to_owned(),
                });
            }
            letters += row.glyphs.len();
        }
        None
    }
}
