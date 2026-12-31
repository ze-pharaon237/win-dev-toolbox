//! Un fichier `.md` ou `.txt` déposé dans la fenêtre (RG-453 à RG-455, ADR 0047).

use std::path::PathBuf;

use eframe::egui::{
    Align2, Area, Context, FontId, Frame, Id, Order, Rect, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, accesskit::Role,
};

use crate::{
    tools::notepad::{
        NotepadTool,
        domain::notes::outside_file::FileFormat,
        texts::Texts,
        ui::{actions::Action, notes::note_actions::NoteAction},
    },
    ui::{components::messages::message, style},
};

const EDGE: f32 = 2.0;
/// Le cadre laisse voir la note.
const OPACITY: f32 = 0.85;

/// RG-454 : pourquoi rien ne s'est ouvert.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropRefusal {
    NotAccepted,
    SeveralFiles,
    ReadOnlyFolder,
}

impl NotepadTool {
    /// `area` : la place de l'outil. Rien ne se dépose devant une question.
    pub(in crate::tools::notepad::ui) fn follow_drop(
        &self,
        ui: &Ui,
        area: Rect,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        if self.has_dialog() || self.opens.picking.is_some() {
            return;
        }
        let (files, is_held) = ui.input(|input| {
            let files = input.raw.dropped_files.iter();
            let files: Vec<PathBuf> = files.map(|file| file.path().to_owned()).collect();
            (files, !input.raw.hovered_files.is_empty())
        });
        if !files.is_empty() {
            actions.push(Action::Notes(NoteAction::Drop(files)));
        } else if is_held && self.files.is_some() {
            show_frame(ui, area, texts);
        }
    }

    /// Le disque n'est pas consulté ici (RG-07) : un dossier nommé `x.md` est refusé à la lecture.
    pub(in crate::tools::notepad::ui) fn receive_drop(
        &mut self,
        ctx: &Context,
        files: Vec<PathBuf>,
    ) {
        let refusal = match <[PathBuf; 1]>::try_from(files) {
            Err(_) => DropRefusal::SeveralFiles,
            Ok([file]) if !FileFormat::is_accepted(&file) => DropRefusal::NotAccepted,
            Ok(_) if self.files.is_none() => DropRefusal::ReadOnlyFolder,
            Ok([file]) => return self.receive_file(ctx, &file),
        };
        self.opens.drop_refusal = Some(refusal);
    }

    pub(in crate::tools::notepad::ui) fn show_drop_refusal(&self, ui: &mut Ui, texts: &Texts) {
        let text = match self.opens.drop_refusal {
            None => return,
            Some(DropRefusal::NotAccepted) => &texts.drop_not_accepted,
            Some(DropRefusal::SeveralFiles) => &texts.drop_one_file,
            Some(DropRefusal::ReadOnlyFolder) => &texts.drop_read_only,
        };
        message::error(ui, text);
    }
}

fn show_frame(ui: &Ui, area: Rect, texts: &Texts) {
    Area::new(Id::unique("notepad_drop"))
        .order(Order::Foreground)
        .fixed_pos(area.min)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            Frame::new().show(ui, |ui| {
                let (rect, response) = ui.allocate_exact_size(area.size(), Sense::hover());
                let visuals = ui.visuals();
                let fill = visuals.window_fill.gamma_multiply(OPACITY);
                ui.painter().rect_filled(rect, style::CARD_RADIUS, fill);
                let edge = Stroke::new(EDGE, visuals.selection.bg_fill);
                ui.painter()
                    .rect_stroke(rect, style::CARD_RADIUS, edge, StrokeKind::Inside);
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    &texts.drop_here,
                    FontId::proportional(style::SECTION_TITLE_SIZE),
                    visuals.strong_text_color(),
                );
                response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &texts.drop_here));
            });
        });
}
