//! La question posée avant de fermer l'appli (RG-102, RG-103, RG-140, ADR 0015), après celle
//! de ce qui n'est pas enregistré (RG-457).

use eframe::egui::{Context, Label, ScrollArea, Ui};

use super::dialog;
use crate::ui::components::buttons::checkbox;
use crate::{
    core::i18n::{ClosingTexts, CommonTexts, Language},
    tools::Answer,
    ui::components::messages::message,
};

/// Beaucoup de noms défilent, et les boutons restent visibles.
const NAMES_HEIGHT: f32 = 160.0;

/// Ce qui est demandé, et ma réponse en cours.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Question {
    /// RG-457 : ce qui attend que je l'enregistre. Demandé d'abord, à part.
    pub unsaved: Vec<String>,
    /// Les outils qui ont un contenu à garder ou non. Vide : il n'y a que des avertissements.
    pub tools: Vec<String>,
    pub warnings: Vec<String>,
    is_remembered: bool,
}

impl Question {
    pub fn new(unsaved: Vec<String>, tools: Vec<String>, warnings: Vec<String>) -> Self {
        Self {
            unsaved,
            tools,
            warnings,
            is_remembered: false,
        }
    }

    pub fn is_needed(&self) -> bool {
        !self.unsaved.is_empty() || !self.tools.is_empty() || !self.warnings.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// « Annuler » : l'appli reste ouverte.
    Stay,
    /// RG-457 : enregistrer ou non. La suite de la question vient ensuite, s'il y en a une.
    Unsaved(bool),
    Close(Option<Answer>),
}

pub fn show(ctx: &Context, question: &mut Question, language: Language) -> Option<Decision> {
    let (texts, common) = (&language.texts().closing, &language.texts().common);
    if !question.unsaved.is_empty() {
        return show_unsaved(ctx, &question.unsaved, texts, common);
    }
    let cancel = (Decision::Stay, common.cancel.as_str());
    let show_warnings = |ui: &mut Ui, warnings: &[String]| {
        for warning in warnings {
            message::warning(ui, warning);
        }
    };
    if question.tools.is_empty() {
        let buttons = [(Decision::Close(None), common.close.as_str()), cancel];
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
        (answer(true), common.keep.as_str()),
        (answer(false), common.do_not_keep.as_str()),
        cancel,
    ];
    let decision = dialog::show(ctx, &texts.keep_title, buttons, Decision::Stay, |ui| {
        // RG-102 : les outils concernés, sans citer leur contenu.
        ui.label(texts.tools.replace("{tools}", &question.tools.join(", ")));
        show_warnings(ui, &question.warnings);
        checkbox::show(ui, &mut question.is_remembered, &texts.remember);
    })?;
    Some(match decision {
        Decision::Close(Some(answer)) => Decision::Close(Some(Answer {
            is_remembered: question.is_remembered,
            ..answer
        })),
        other => other,
    })
}

fn show_unsaved(
    ctx: &Context,
    names: &[String],
    texts: &ClosingTexts,
    common: &CommonTexts,
) -> Option<Decision> {
    let buttons = [
        (Decision::Unsaved(true), common.save.as_str()),
        (Decision::Unsaved(false), common.do_not_save.as_str()),
        (Decision::Stay, common.cancel.as_str()),
    ];
    dialog::show(ctx, &common.save_question, buttons, Decision::Stay, |ui| {
        ui.label(&texts.unsaved);
        let names_list = ScrollArea::vertical().max_height(NAMES_HEIGHT);
        names_list.show(ui, |ui| {
            for name in names {
                ui.add(Label::new(name).truncate());
            }
        });
    })
}
