//! Une note verrouillée, à la place de son texte, et ce qui la verrouille : le clic droit, la fermeture de
//! l'onglet ou le délai (RG-526, RG-567).

use std::time::Duration;

use eframe::egui::{Context, RichText, Ui};
use egui_phosphor::regular as icons;

use crate::{
    system::windows_identity::Method,
    tools::notepad::{
        NotepadTool, OpenNote,
        domain::notes::{
            note_files::ReadProblem, note_index::NoteId, note_list::NoteList,
            protection::Protection,
        },
        texts::Texts,
        ui::{actions::Action, notes::note_actions::NoteAction},
    },
    ui::style,
};

/// En secondes : un délai de plusieurs jours est revu de temps en temps.
const LONGEST_WAIT: f64 = 3600.0;

/// RG-522 : le dessin devant le nom, dans la liste.
pub fn icon(protection: Protection, is_locked: bool) -> Option<&'static str> {
    match protection {
        Protection::None => None,
        Protection::Encrypted => Some(icons::LOCK_SIMPLE),
        Protection::Hello | Protection::Password if is_locked => Some(icons::LOCK_KEY),
        Protection::Hello | Protection::Password => Some(icons::LOCK_KEY_OPEN),
    }
}

impl NotepadTool {
    pub(in crate::tools::notepad::ui) fn show_locked_note(
        &self,
        ui: &mut Ui,
        id: NoteId,
        method: Method,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let name = self.list.as_ref().map_or("", |list| list.name(id));
        let title = format!("{} {name}", icons::LOCK_KEY);
        ui.label(RichText::new(title).size(style::SECTION_TITLE_SIZE));
        ui.weak(texts.locked_note(method));
        // Une seule demande de Windows à la fois.
        ui.add_enabled_ui(self.encryption.check.is_none(), |ui| {
            if ui.button(&texts.unlock).clicked() {
                actions.push(Action::Notes(NoteAction::Unlock(id)));
            }
        });
    }

    /// Le texte quitte l'écran tout de suite, et la mémoire dès qu'il est enregistré.
    pub(in crate::tools::notepad::ui) fn lock_note(&mut self, ctx: &Context, id: NoteId) {
        let Some(files) = self.files.clone() else {
            return;
        };
        let Some(at) = files.unlocked_at(id) else {
            return;
        };
        if self.note.as_ref().is_some_and(|note| note.id == id) {
            self.put_away();
        }
        self.notice_changes(ctx.input(|input| input.time));
        files.lock(id);
        self.resting.remove(&id);
        self.exports.asked.take_if(|export| export.is_of(id));
        self.searches.everywhere.search_again();
        let list = self.list.as_ref().filter(|list| list.has_tab(id));
        if let Some(method) = list.and_then(|list| list.protection(id).method()) {
            self.unreadable.insert(id, ReadProblem::Locked(method));
        }
        if self.others.contains_key(&id) {
            self.encryption.locking.insert(id, at);
        }
    }

    /// Rend vrai si « Déverrouiller » était affiché à la place de cette note.
    pub(super) fn forget_locked_view(&mut self, id: NoteId) -> bool {
        let is_locked_view = matches!(self.unreadable.get(&id), Some(ReadProblem::Locked(_)));
        is_locked_view && self.unreadable.remove(&id).is_some()
    }

    /// À chaque image : le délai, les onglets fermés, puis ce qui attend d'être enregistré.
    pub(in crate::tools::notepad) fn follow_locks(&mut self, ctx: &Context) {
        let Some(files) = self.files.clone() else {
            return;
        };
        let now = ctx.input(|input| input.time);
        for (id, at) in files.all_unlocked() {
            // « Annuler » peut encore remettre en place une note supprimée.
            if self.removing.contains_key(&id) {
                continue;
            }
            let Some(list) = &self.list else { return };
            let is_open = list.has_tab(id) || self.others.contains_key(&id);
            if list.protection(id).method().is_none() || !is_open {
                files.lock(id);
                continue;
            }
            let left = at + self.settings.pin_delay.seconds() - now;
            if left > 0.0 {
                ctx.request_repaint_after(Duration::from_secs_f64(left.min(LONGEST_WAIT)));
            } else if !self
                .loaded()
                .any(|note| note.id == id && note.cannot_leave())
            {
                self.lock_note(ctx, id);
            }
        }
        self.finish_locking(ctx);
    }

    fn finish_locking(&mut self, ctx: &Context) {
        for (id, at) in std::mem::take(&mut self.encryption.locking) {
            let Some(note) = self.others.get(&id) else {
                continue;
            };
            let keeping = &note.keeping;
            let is_safe =
                !keeping.is_unsaved() || (keeping.is_waiting_for_me() && keeping.is_backed_up());
            if is_safe {
                self.others.remove(&id);
            } else if note.cannot_leave() {
                // Rien ne se perd : elle reste ouverte, et la barre du bas dit pourquoi.
                if let Some(files) = &self.files {
                    files.unlock(id, at);
                }
                self.forget_locked_view(id);
                self.searches.everywhere.search_again();
                if self.list.as_ref().and_then(NoteList::shown) == Some(id) {
                    self.show_current_tab(ctx);
                }
            } else {
                if keeping.due(0).is_some() {
                    self.save(ctx, id);
                } else if keeping.backup_due(0).is_some() {
                    self.back_up(ctx, id);
                }
                self.encryption.locking.insert(id, at);
            }
        }
    }
}

impl OpenNote {
    /// L'enregistrer vient d'échouer, et son texte n'est nulle part ailleurs. RG-358 : ou je dois choisir
    /// entre deux versions.
    fn cannot_leave(&self) -> bool {
        let keeping = &self.keeping;
        !keeping.is_saving()
            && !(keeping.is_waiting_for_me() && keeping.is_backed_up())
            && (keeping.is_blocked()
                || keeping.has_failed_backup()
                || (keeping.failure().is_some() && !keeping.is_manual()))
    }
}
