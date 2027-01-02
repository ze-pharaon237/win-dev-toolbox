//! Le mot de passe d'une sauvegarde à restaurer (RG-773).

use std::path::PathBuf;

use eframe::egui::{Context, Key};

use crate::{
    core::{backup_file::Failure, i18n::Language, secret::Secret},
    ui::components::{dialogs::dialog, messages::message, secret_field},
};

const WIDTH: f32 = 440.0;
const GAP: f32 = 8.0;

pub struct PasswordForm {
    pub path: PathBuf,
    pub password: Secret,
    /// Le précédent était faux.
    pub is_wrong: bool,
    has_focus: bool,
}

impl PasswordForm {
    pub fn new(path: PathBuf, is_wrong: bool) -> Self {
        Self {
            path,
            password: Secret::default(),
            is_wrong,
            has_focus: false,
        }
    }
}

/// Rend vrai pour continuer, faux pour abandonner.
pub fn show(ctx: &Context, form: &mut PasswordForm, language: Language) -> Option<bool> {
    let (texts, common) = (&language.texts().data, &language.texts().common);
    let problem = form
        .password
        .is_empty()
        .then_some(texts.password_needed.as_str());
    let buttons = [
        (true, &*texts.proceed, problem),
        (false, &*common.cancel, None),
    ];
    let mut is_validated = false;
    let title = &texts.password_title;
    let answer = dialog::show_choices(ctx, title, WIDTH, buttons, false, |ui| {
        let field = secret_field::show(ui, &texts.password, &mut form.password);
        if !form.has_focus {
            form.has_focus = true;
            field.request_focus();
        }
        is_validated = field.has_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        if form.is_wrong {
            ui.add_space(GAP);
            message::error(ui, texts.failures.of(Failure::WrongPassword));
        }
    });
    let is_validated = is_validated && !form.password.is_empty();
    answer.or(is_validated.then_some(true))
}
