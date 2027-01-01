//! Ce qui demande mon attention, au-dessus de la note : un fichier illisible (RG-359), ou changé hors
//! de l'appli (RG-358).

use eframe::egui::Ui;

use super::actions::{Action, FileAction};
use crate::{
    tools::notepad::{
        domain::notes::{
            keeping::{Failure, Keeping},
            note_files::ReadProblem,
        },
        texts::Texts,
    },
    ui::components::messages::message,
};

pub fn show(
    ui: &mut Ui,
    texts: &Texts,
    // Vrai pour un fichier modifié sur place.
    problem: Option<(ReadProblem, bool)>,
    keeping: &Keeping,
    actions: &mut Vec<Action>,
) {
    if let Some((problem, is_outside)) = problem {
        message::error(ui, texts.read_problem(problem, is_outside));
    }
    if keeping.failure() != Some(Failure::ChangedOutside) {
        return;
    }
    message::warning(ui, &texts.changed_outside);
    // Un seul choix à la fois : le disque n'a pas encore répondu au premier.
    ui.add_enabled_ui(!keeping.is_saving(), |ui| {
        ui.horizontal(|ui| {
            for (text, help, action) in [
                (
                    &texts.keep_mine,
                    &texts.keep_mine_help,
                    Action::File(FileAction::KeepMine),
                ),
                (
                    &texts.take_file,
                    &texts.take_file_help,
                    Action::File(FileAction::TakeFile),
                ),
            ] {
                if ui.button(text).on_hover_text(help).clicked() {
                    actions.push(action);
                }
            }
        });
    });
}
