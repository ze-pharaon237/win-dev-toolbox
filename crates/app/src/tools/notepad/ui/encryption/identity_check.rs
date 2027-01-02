//! Demander à Windows de me reconnaître, puis faire ce que je voulais (RG-526, RG-527, RG-759, RG-764).

use std::{
    path::PathBuf,
    sync::{
        Arc,
        mpsc::{self, Receiver, TryRecvError},
    },
    thread,
};

use eframe::egui::{Context, Ui};

use crate::{
    system::windows_identity::{self, Method, Obstacle, Verification},
    tools::notepad::{
        NotepadTool,
        domain::notes::{note_files::Access, note_index::NoteId, protection::Protection},
        texts::Texts,
    },
    ui::components::dialogs::dialog,
};

/// Ce que je voulais faire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AfterCheck {
    Show,
    Export,
    Duplicate,
    Protect(Protection),
    /// RG-781 : ce fichier, qui n'est pas encore une note.
    Import(PathBuf),
}

/// Ce que Windows doit vérifier, et pourquoi.
#[derive(Clone)]
pub struct Wish {
    /// Rien pour un fichier à importer.
    id: Option<NoteId>,
    then: AfterCheck,
    method: Method,
    /// Affiché par Windows.
    message: String,
    /// RG-764 : l'autre méthode, si celle de la note ne peut pas servir.
    accepts_other: bool,
}

/// La demande affichée par Windows.
pub struct IdentityCheck {
    wish: Wish,
    answer: Receiver<Answer>,
}

struct Answer {
    verification: Verification,
    /// RG-764 : l'autre méthode peut servir.
    has_other: bool,
}

/// RG-764 : la méthode de la note ne peut pas servir, et l'autre est proposée.
pub struct OtherMethod {
    wish: Wish,
    obstacle: Obstacle,
}

impl NotepadTool {
    /// Tout de suite si la note n'est pas verrouillée. Retirer l'authentification la demande toujours
    /// (RG-527). La mettre aussi : une note ne doit pas se verrouiller avec une méthode qui ne marche pas
    /// (RG-759).
    pub(in crate::tools::notepad::ui) fn with_identity(
        &mut self,
        ctx: &Context,
        id: NoteId,
        then: AfterCheck,
        texts: &Texts,
    ) {
        let Some(list) = &self.list else { return };
        let current = list.protection(id).method();
        let (added, is_change) = match then {
            AfterCheck::Protect(protection) => (protection.method(), true),
            _ => (None, false),
        };
        let needed = added.or(current.filter(|_| is_change || self.is_locked(id)));
        let Some(method) = needed else {
            return self.after_identity(ctx, Some(id), then, Access::Usual, texts);
        };
        let wish = Wish {
            id: Some(id),
            then,
            method,
            message: texts.identity_message(list.name(id)),
            accepts_other: added.is_none(),
        };
        self.ask_identity(ctx, wish);
    }

    fn ask_identity(&mut self, ctx: &Context, wish: Wish) {
        // Windows affiche déjà une demande.
        if self.encryption.check.is_some() {
            return;
        }
        let window = windows_identity::active_window();
        let ask = Arc::clone(&self.encryption.ask);
        let find_obstacle = Arc::clone(&self.encryption.find_obstacle);
        let (sender, answer) = mpsc::channel();
        let Wish {
            method,
            accepts_other,
            ..
        } = wish;
        let message = wish.message.clone();
        self.encryption.check = Some(IdentityCheck { wish, answer });
        let ctx = ctx.clone();
        // ADR 0053 : pas dans le thread de l'outil, qui doit pouvoir enregistrer pendant ce temps.
        thread::spawn(move || {
            let verification = ask(method, window, &message);
            let is_impossible = matches!(verification, Verification::Impossible(_));
            let has_other =
                is_impossible && accepts_other && find_obstacle(method.other()).is_none();
            let _ = sender.send(Answer {
                verification,
                has_other,
            });
            ctx.request_repaint();
        });
    }

    /// À chaque image de l'outil.
    pub(in crate::tools::notepad) fn follow_identity(&mut self, ctx: &Context, texts: &Texts) {
        if self.encryption.check.is_none()
            && let Some((path, method)) = self.opens.locked.take()
        {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let wish = Wish {
                id: None,
                method,
                message: texts.identity_message(&name),
                then: AfterCheck::Import(path),
                accepts_other: true,
            };
            self.ask_identity(ctx, wish);
        }
        let Some(check) = &self.encryption.check else {
            return;
        };
        let answer = match check.answer.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Answer {
                verification: Verification::Impossible(Obstacle::Failed),
                has_other: false,
            },
            Ok(answer) => answer,
        };
        let Some(IdentityCheck { wish, .. }) = self.encryption.check.take() else {
            return;
        };
        if !self.is_wanted(&wish) {
            return;
        }
        match answer.verification {
            Verification::Accepted => {
                let access = Access::IdentityAccepted;
                self.after_identity(ctx, wish.id, wish.then, access, texts);
            }
            Verification::Cancelled => {}
            Verification::Impossible(obstacle) if answer.has_other => {
                self.encryption.other_method = Some(OtherMethod { wish, obstacle });
                return;
            }
            problem => self.encryption.identity_problem = Some((wish.method, problem)),
        }
        self.focus_note();
    }

    /// La note a pu être supprimée entre-temps.
    fn is_wanted(&self, wish: &Wish) -> bool {
        let list = self.list.as_ref();
        list.is_some_and(|list| wish.id.is_none_or(|id| list.get(id).is_some()))
    }

    /// RG-764
    pub(in crate::tools::notepad) fn show_other_method(&mut self, ui: &Ui, texts: &Texts) {
        let Some(asked) = self.encryption.other_method.take() else {
            return;
        };
        if !self.is_wanted(&asked.wish) {
            return;
        }
        let problem = Verification::Impossible(asked.obstacle);
        let method = asked.wish.method;
        let buttons = [
            (true, texts.use_method(method.other())),
            (false, &*texts.common().cancel),
        ];
        let title = &texts.other_method_title;
        let answer = dialog::show(ui.ctx(), title, buttons, false, |ui| {
            ui.label(texts.identity_problem(method, problem));
            ui.label(&texts.other_method_help);
        });
        match answer {
            None => self.encryption.other_method = Some(asked),
            Some(false) => self.focus_note(),
            Some(true) => {
                let wish = Wish {
                    method: method.other(),
                    accepts_other: false,
                    ..asked.wish
                };
                self.ask_identity(ui.ctx(), wish);
            }
        }
    }

    /// `id` : rien pour un fichier à importer.
    fn after_identity(
        &mut self,
        ctx: &Context,
        id: Option<NoteId>,
        then: AfterCheck,
        access: Access,
        texts: &Texts,
    ) {
        let then = match then {
            AfterCheck::Import(path) => return self.import(ctx, path, access),
            then => then,
        };
        let Some(id) = id else { return };
        match then {
            AfterCheck::Show => {
                self.unlock(ctx, id);
                self.show_note(ctx, id);
            }
            AfterCheck::Export => self.ask_to_export(id, access),
            AfterCheck::Duplicate => self.duplicate_note(ctx, id, texts, access),
            AfterCheck::Protect(protection) => {
                if protection.method().is_some() {
                    self.unlock(ctx, id);
                }
                self.protect_note(ctx, id, protection, access);
                self.focus_note();
            }
            AfterCheck::Import(_) => {}
        }
    }

    fn unlock(&mut self, ctx: &Context, id: NoteId) {
        if let Some(files) = &self.files {
            files.unlock(id, ctx.input(|input| input.time));
        }
        // Son texte est peut-être encore en mémoire, le temps d'être enregistré.
        self.encryption.locking.remove(&id);
        self.forget_locked_view(id);
        self.searches.everywhere.search_again();
    }

    /// RG-526
    pub(in crate::tools::notepad) fn is_locked(&self, id: NoteId) -> bool {
        let list = self.list.as_ref();
        let asks_identity = list.is_some_and(|list| list.protection(id).method().is_some());
        let files = self.files.as_ref();
        asks_identity && files.is_none_or(|files| files.unlocked_at(id).is_none())
    }
}
