//! La question posée avant de fermer l'appli (RG-102, RG-103, RG-140, ADR 0015).

use eframe::egui::{Context, Ui};

use super::{dialog, message};
use crate::{core::i18n::Language, tools::Answer};

/// Ce qui est demandé, et ma réponse en cours.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    /// Les outils qui ont un contenu à garder ou non. Vide : il n'y a que des avertissements.
    pub tools: Vec<String>,
    pub warnings: Vec<String>,
    is_remembered: bool,
}

impl Question {
    pub fn new(tools: Vec<String>, warnings: Vec<String>) -> Self {
        Self {
            tools,
            warnings,
            is_remembered: false,
        }
    }

    pub fn is_needed(&self) -> bool {
        !self.tools.is_empty() || !self.warnings.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// « Annuler » : l'appli reste ouverte.
    Stay,
    Close(Option<Answer>),
}

pub fn show(ctx: &Context, question: &mut Question, language: Language) -> Option<Decision> {
    let texts = &language.texts().closing;
    let cancel = (Decision::Stay, texts.cancel.as_str());
    let show_warnings = |ui: &mut Ui, warnings: &[String]| {
        for warning in warnings {
            message::warning(ui, warning);
        }
    };
    if question.tools.is_empty() {
        let buttons = [(Decision::Close(None), texts.close.as_str()), cancel];
        return dialog::show(ctx, &texts.close_title, buttons, Decision::Stay, |ui| {
            show_warnings(ui, &question.warnings);
        });
    }
    let answer = |keeps| {
        Decision::Close(Some(Answer {
            keeps,
            is_remembered: false,
        }))
    };
    let buttons = [
        (answer(true), texts.keep.as_str()),
        (answer(false), texts.discard.as_str()),
        cancel,
    ];
    let decision = dialog::show(ctx, &texts.keep_title, buttons, Decision::Stay, |ui| {
        // RG-102 : les outils concernés, sans citer leur contenu.
        ui.label(texts.tools.replace("{tools}", &question.tools.join(", ")));
        show_warnings(ui, &question.warnings);
        ui.checkbox(&mut question.is_remembered, &texts.remember);
    })?;
    Some(match decision {
        Decision::Close(Some(answer)) => Decision::Close(Some(Answer {
            is_remembered: question.is_remembered,
            ..answer
        })),
        other => other,
    })
}
