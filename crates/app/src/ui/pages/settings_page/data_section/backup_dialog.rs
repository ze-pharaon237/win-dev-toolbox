//! Ce que je choisis avant de sauvegarder : le mot de passe, et ce que deviendra le contenu chiffré
//! (RG-769, RG-770).

use std::{mem, sync::Arc};

use eframe::egui::{Context, Ui};

use crate::{
    core::{
        backup::{Choices, Survey},
        i18n::{DataTexts, Language},
        secret::Secret,
    },
    ui::components::{
        buttons::{checkbox, radio_button},
        dialogs::dialog,
        messages::message,
        secret_field,
    },
};

const WIDTH: f32 = 480.0;
const GAP: f32 = 8.0;

pub struct BackupForm {
    pub survey: Survey,
    is_protected: bool,
    passwords: [Secret; 2],
    keeps_encryption: bool,
}

impl BackupForm {
    pub fn new(survey: Survey) -> Self {
        Self {
            // RG-770 : obligatoire s'il y a du contenu chiffré.
            is_protected: survey.sealed() > 0,
            survey,
            passwords: Default::default(),
            keeps_encryption: true,
        }
    }

    /// Pourquoi « Sauvegarder… » est grisé.
    fn problem<'a>(&self, texts: &'a DataTexts) -> Option<&'a str> {
        let [first, second] = &self.passwords;
        if !self.is_protected {
            None
        } else if first.is_empty() {
            Some(&texts.password_needed)
        } else if first != second {
            Some(&texts.passwords_differ)
        } else {
            None
        }
    }

    /// Un seul mot de passe continue, l'autre est effacé avec le formulaire.
    pub fn into_work(mut self) -> (Survey, Choices) {
        let password = self
            .is_protected
            .then(|| Arc::new(mem::take(&mut self.passwords[0])));
        let choices = Choices {
            password,
            keeps_encryption: self.keeps_encryption,
        };
        (self.survey, choices)
    }
}

/// Rend vrai pour continuer, faux pour abandonner.
pub fn show(ctx: &Context, form: &mut BackupForm, language: Language) -> Option<bool> {
    let (texts, common) = (&language.texts().data, &language.texts().common);
    let buttons = [
        (true, &*texts.backup_button, form.problem(texts)),
        (false, &*common.cancel, None),
    ];
    dialog::show_choices(ctx, &texts.backup_title, WIDTH, buttons, false, |ui| {
        show_form(ui, form, texts);
    })
}

fn show_form(ui: &mut Ui, form: &mut BackupForm, texts: &DataTexts) {
    let sealed = form.survey.sealed();
    if sealed > 0 {
        ui.label(texts.sealed(sealed));
        ui.add_space(GAP);
        ui.label(&texts.after_restoring);
        for (keeps, name, help) in [
            (true, &texts.keep_encryption, &texts.keep_encryption_help),
            (false, &texts.decrypt, &texts.decrypt_help),
        ] {
            radio_button::value(ui, &mut form.keeps_encryption, keeps, name);
            radio_button::show_detail(ui, help);
        }
    } else {
        let was_protected = form.is_protected;
        checkbox::show(ui, &mut form.is_protected, &texts.protect);
        if was_protected && !form.is_protected {
            form.passwords.iter_mut().for_each(Secret::clear);
        }
    }
    ui.add_space(GAP);
    if !form.is_protected {
        ui.weak(&texts.unprotected);
        return;
    }
    let [first, second] = &mut form.passwords;
    secret_field::show(ui, &texts.password, first);
    secret_field::show(ui, &texts.repeat_password, second);
    ui.add_space(GAP);
    message::warning(ui, &texts.forgotten);
}
