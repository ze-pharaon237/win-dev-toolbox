//! Ce que je peux faire dans la page, et ce que cela change (RG-89, RG-104 à RG-114).

use eframe::egui::Ui;

use super::blocks::signature_block;
use crate::{
    core::logger::TaskEnd,
    tools::jwt::{
        Interruption, JwtTool, Source, Wishes,
        domain::{
            analysis::ContentKind,
            signing::{
                algorithm::{Algorithm, Named},
                key::KeyNotes,
                secret::Encoding,
            },
            token::{self, dates::Lifetime},
        },
    },
    ui::components::text_field::Change,
};

/// RG-127 : ce qui s'ajoute devant le token copié.
const BEARER: &str = "Bearer ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Token(Change),
    Header(Change),
    Content(Change),
    Secret(Change),
    /// RG-84 : la clé PEM vient de changer.
    Key(Change),
    /// RG-86 : retirer la clé, sans attendre.
    RemoveKey,
    Encoding(Encoding),
    Algorithm(Algorithm),
    Lifetime(Lifetime),
    /// RG-107 : « Signer avec cette clé ».
    Sign,
    /// RG-104, RG-168 : « Original ».
    Original,
    /// RG-130 : remettre un ancien token en place, ou le supprimer. Sa place dans la liste.
    Restore(usize),
    ForgetOld(usize),
    Copy(Copy),
    Format,
    Cancel,
    Update,
    Clear,
}

/// Ce qui peut être copié. RG-139 : pour la signature, c'est le secret ou la clé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Copy {
    Token,
    Bearer,
    Header,
    Content,
    Secret,
}

/// Quand calculer, du moins pressé au plus pressé.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Need {
    Nothing,
    /// RG-129 : après une pause dans la saisie.
    Later,
    Now,
}

impl From<Change> for Need {
    fn from(change: Change) -> Self {
        match change {
            Change::Typed => Self::Later,
            Change::Pasted => Self::Now,
        }
    }
}

impl JwtTool {
    pub(in crate::tools::jwt) fn act(&mut self, ui: &Ui, action: Action, now: i64) -> Need {
        match action {
            Action::Token(change) => self.follow_token(change, now),
            Action::Header(change) => {
                self.follow_json();
                self.wishes.format_header = change == Change::Pasted;
                // L'en-tête a son propre `alg` (RG-90).
                self.wishes.algorithm = None;
                self.wishes.creates_content = true;
                change.into()
            }
            Action::Content(change) => {
                self.follow_json();
                // RG-72 : un contenu qui n'était pas du JSON vient d'être remplacé.
                self.kind = ContentKind::Json;
                self.wishes.format_content = change == Change::Pasted;
                self.wishes.creates_content = false;
                change.into()
            }
            Action::Secret(change) => change.into(),
            Action::Key(change) => {
                // Le résumé affiché était celui de l'ancienne clé.
                self.report.key = KeyNotes::default();
                change.into()
            }
            Action::RemoveKey => {
                self.key.erase(ui.ctx(), signature_block::key_id());
                self.report.key = KeyNotes::default();
                Need::Now
            }
            Action::Encoding(encoding) => {
                self.encoding = encoding;
                Need::Now
            }
            Action::Algorithm(algorithm) => {
                self.algorithm = Named::Known(algorithm);
                self.wishes.algorithm = Some(algorithm);
                if !self.is_empty() {
                    self.follow_json();
                }
                Need::Now
            }
            Action::Lifetime(lifetime) => {
                self.follow_json();
                self.wishes.lifetime = Some((lifetime, now));
                Need::Now
            }
            Action::Sign => {
                self.follow_json();
                self.wishes.signs = true;
                Need::Now
            }
            Action::Original => self.restore_original(now),
            Action::Restore(index) => self.restore_old(index, now),
            Action::ForgetOld(index) => {
                self.old_tokens.take(index);
                self.old_revision += 1;
                Need::Nothing
            }
            Action::Copy(copy) => {
                if self.is_ready(copy) {
                    self.copy_now(ui, copy);
                    return Need::Nothing;
                }
                self.copy = Some(copy);
                // Un calcul déjà lancé finira de lui-même.
                if self.due.is_some() {
                    Need::Now
                } else {
                    Need::Nothing
                }
            }
            Action::Format => {
                // Un token encore en cours de lecture passe avant : son JSON sera déjà en forme.
                let is_reading = self.source == Source::Token && self.is_waiting();
                if is_reading || (self.header.is_blank() && self.content.is_blank()) {
                    return Need::Nothing;
                }
                self.follow_json();
                self.wishes.format_header = true;
                self.wishes.format_content = true;
                Need::Now
            }
            Action::Cancel => {
                let elapsed = self.worker.waiting_for().unwrap_or_default();
                self.worker.cancel();
                self.log(TaskEnd::Cancelled, elapsed);
                self.interrupt(Interruption::Cancelled);
                Need::Nothing
            }
            Action::Update => Need::Now,
            // RG-98 : son fichier et ses anciens tokens aussi, sans attendre.
            Action::Clear => {
                self.empty_page(ui.ctx());
                self.save_page();
                Need::Nothing
            }
        }
    }

    /// Le token vient d'être tapé ou collé.
    fn follow_token(&mut self, change: Change, now: i64) -> Need {
        // RG-118 : l'ancien token, avec ses modifications, rejoint l'historique de la page.
        if let Some(previous) = self.token.take_previous()
            && change == Change::Pasted
        {
            let pasted = self.token.text().to_owned();
            self.archive(previous, &pasted, now);
        }
        self.source = Source::Token;
        self.wishes = Wishes::default();
        if change == Change::Pasted && self.token.was_replaced {
            // RG-104 : un autre token est collé, il devient le token d'origine.
            self.original = Some(self.token.text().to_owned());
            // RG-143 : le choix est redemandé pour un autre token.
            self.forget_locks();
        }
        change.into()
    }

    fn restore_original(&mut self, now: i64) -> Need {
        let Some(original) = self.original.clone() else {
            return Need::Nothing;
        };
        self.archive(self.token.text().to_owned(), &original, now);
        self.token.set(original);
        self.source = Source::Token;
        self.wishes = Wishes::default();
        Need::Now
    }

    fn restore_old(&mut self, index: usize, now: i64) -> Need {
        let Some(draft) = self.old_tokens.take(index) else {
            return Need::Nothing;
        };
        self.archive(self.token.text().to_owned(), &draft.token, now);
        self.old_revision += 1;
        self.show_draft(draft);
        // RG-143 : le choix est redemandé pour un autre token.
        self.forget_locks();
        Need::Now
    }

    fn forget_locks(&mut self) {
        for field in [&mut self.token, &mut self.header, &mut self.content] {
            field.set_lock(None);
        }
    }

    /// RG-89 : à partir de maintenant, le token suit le JSON.
    fn follow_json(&mut self) {
        if self.source == Source::Token {
            self.source = Source::Json;
            self.token.text().clone_into(&mut self.base);
            self.is_base_signed_here = false;
        }
    }

    /// Faux si le texte à copier attend encore un calcul (RG-129).
    fn is_ready(&self, copy: Copy) -> bool {
        let is_source = match copy {
            Copy::Token | Copy::Bearer => self.source == Source::Token,
            Copy::Header | Copy::Content => self.source == Source::Json,
            Copy::Secret => true,
        };
        is_source || !self.is_waiting()
    }

    /// RG-153 : exactement ce qui est affiché.
    pub(in crate::tools::jwt) fn copy_now(&self, ui: &Ui, copy: Copy) {
        // RG-93
        let is_token = matches!(copy, Copy::Token | Copy::Bearer);
        if is_token && !self.report.up_to_date && self.source == Source::Json {
            return;
        }
        let text = match copy {
            Copy::Token => self.token.text().to_owned(),
            // Le token a pu être collé avec « Bearer » : il ne s'ajoute pas deux fois.
            Copy::Bearer => format!("{BEARER}{}", token::clean(self.token.text())),
            Copy::Header => self.header.text().to_owned(),
            Copy::Content => self.content.text().to_owned(),
            Copy::Secret => self.credential_field().text().to_owned(),
        };
        if !text.trim().is_empty() {
            ui.copy_text(text);
        }
    }

    /// RG-93 : la copie du token. Pendant l'attente, elle est possible et se fera après.
    pub(super) fn can_copy_token(&self) -> bool {
        if self.interruption.is_some() {
            return false;
        }
        if self.is_waiting() {
            return !self.is_empty();
        }
        self.report.up_to_date && !self.token.is_blank()
    }

    /// RG-104, RG-168
    pub(in crate::tools::jwt) fn can_restore_original(&self) -> bool {
        self.original
            .as_deref()
            .is_some_and(|original| self.source == Source::Json || self.token.text() != original)
    }
}
