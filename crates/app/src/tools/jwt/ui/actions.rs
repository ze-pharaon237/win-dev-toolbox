//! Ce que je peux faire dans la page, et ce que cela change (RG-89, RG-104 à RG-114).

use eframe::egui::Ui;

use super::text_field::Change;
use crate::{
    core::logger::TaskEnd,
    tools::jwt::{
        Interruption, JwtTool, Source, Wishes,
        domain::{
            algorithm::{Algorithm, Named},
            analysis::{ContentKind, Report},
            dates::Lifetime,
            secret::Encoding,
            token,
        },
    },
};

/// RG-127 : ce qui s'ajoute devant le token copié.
const BEARER: &str = "Bearer ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Token(Change),
    Header(Change),
    Content(Change),
    Secret(Change),
    Encoding(Encoding),
    Algorithm(Algorithm),
    Lifetime(Lifetime),
    /// RG-107 : « Signer avec cette clé ».
    Sign,
    /// RG-104, RG-157 : « Original ».
    Original,
    Copy(Copy),
    Format,
    Cancel,
    Update,
    Clear,
}

/// Ce qui peut être copié. RG-139 : pour la signature, c'est le secret.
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
            Action::Token(change) => {
                self.source = Source::Token;
                self.wishes = Wishes::default();
                if change == Change::Pasted && self.token.was_replaced {
                    // RG-104 : un autre token est collé, il devient le token d'origine.
                    self.original = Some(self.token.text().to_owned());
                    // RG-143 : le choix est redemandé pour un autre token.
                    for field in [&mut self.token, &mut self.header, &mut self.content] {
                        field.forget_lock();
                    }
                }
                change.into()
            }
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
            Action::Original => {
                let Some(original) = &self.original else {
                    return Need::Nothing;
                };
                self.token.set(original.clone());
                self.source = Source::Token;
                self.wishes = Wishes::default();
                Need::Now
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
            // RG-98 : les champs sont déjà vidés.
            Action::Clear => {
                self.worker.cancel();
                self.encoding = Encoding::default();
                self.is_secret_shown = false;
                self.kind = ContentKind::default();
                self.algorithm = Named::Known(Algorithm::default());
                self.report = Report::default();
                self.source = Source::Token;
                self.original = None;
                self.base = String::new();
                self.is_base_signed_here = false;
                self.wishes = Wishes::default();
                self.due = None;
                self.copy = None;
                self.interruption = None;
                Need::Nothing
            }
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
            Copy::Secret => self.secret.text().to_owned(),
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

    /// RG-157
    pub(in crate::tools::jwt) fn can_restore_original(&self) -> bool {
        self.original
            .as_deref()
            .is_some_and(|original| self.source == Source::Json || self.token.text() != original)
    }
}
