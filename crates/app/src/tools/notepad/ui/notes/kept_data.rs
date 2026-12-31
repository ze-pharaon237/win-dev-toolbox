//! Ce que le bloc-notes propose de vider dans le panneau « Mémoire » (RG-621, RG-622).

use crate::{
    core::{
        i18n::Language,
        kept_data::{self, KeptData, UNDO_HISTORY},
    },
    tools::notepad::{NotepadTool, OpenNote, Undo, View, domain::editing::Editing, texts::Texts},
};

const HIDDEN_NOTES: &str = "hidden_notes";

impl NotepadTool {
    pub(in crate::tools::notepad) fn list_kept_data(&self, language: Language) -> Vec<KeptData> {
        let texts = Texts::of(language);
        let of_notes = self.loaded().flat_map(OpenNote::editings);
        let of_notes = of_notes.map(Editing::undo_memory).sum::<usize>();
        // RG-420 : celui des notes déjà libérées.
        let at_rest = self.resting.values().map(|resting| resting.undo_memory());
        vec![
            KeptData {
                key: HIDDEN_NOTES,
                name: &texts.hidden_notes,
                loss: &texts.hidden_notes_loss,
                bytes: self.saved_hidden_notes().map(OpenNote::memory).sum(),
            },
            kept_data::undo_history(language, of_notes + at_rest.sum::<usize>()),
        ]
    }

    /// RG-622 : une note qui n'est pas encore enregistrée n'en fait pas partie.
    fn saved_hidden_notes(&self) -> impl Iterator<Item = &OpenNote> {
        let is_saved = |note: &&OpenNote| !note.keeping.is_unsaved() && note.bytes() > 0;
        self.others.values().filter(is_saved)
    }

    pub(in crate::tools::notepad) fn forget_kept_data(&mut self, key: &str) {
        match key {
            HIDDEN_NOTES => {
                let ids: Vec<_> = self.saved_hidden_notes().map(|note| note.id).collect();
                for id in ids {
                    self.release(id);
                }
            }
            UNDO_HISTORY => {
                self.resting.clear();
                for note in self.loaded_mut() {
                    note.forget_undo();
                }
                // RG-386 : son « Annuler » vient de l'historique.
                self.undo
                    .take_if(|(_, undo)| matches!(undo, Undo::Accordion(_)));
            }
            _ => {}
        }
    }
}

impl OpenNote {
    /// La note, puis son code source s'il est ouvert ou vient d'être quitté.
    fn editings(&self) -> impl Iterator<Item = &Editing> {
        let shown = match &self.view {
            View::Source(source) => Some(source),
            _ => None,
        };
        let sources = shown.into_iter().chain(&self.last_source);
        [&self.editing]
            .into_iter()
            .chain(sources.map(|source| source.editing()))
    }

    fn memory(&self) -> usize {
        self.editings().map(|editing| editing.text().memory()).sum()
    }

    fn forget_undo(&mut self) {
        self.editing.forget_undo();
        if let View::Source(source) = &mut self.view {
            source.forget_undo();
        }
        if let Some(source) = &mut self.last_source {
            source.forget_undo();
        }
    }
}
