//! Les fenêtres d'un thème : son nom, à la création, à l'import ou pour en changer (RG-597, RG-598, RG-614), et
//! la confirmation avant de le supprimer (RG-599).

use eframe::egui::{Context, Key, TextEdit, WidgetInfo, accesskit::Role as WidgetRole};

use super::{ThemeDialog, ThemeEditing, theme_button::native_name, theme_files::FileProblem};
use crate::ui::components::line_field;
use crate::{
    core::{
        i18n::Language,
        settings::ThemeChoice,
        themes::{MAX_NAME, NativeTheme, Rgb, Role, Themes},
    },
    ui::components::{dialogs::dialog, messages::message},
};

const WIDTH: f32 = 440.0;

/// Les textes d'une fenêtre qui demande un nom.
struct NameQuestion<'a> {
    title: &'a str,
    help: &'a str,
    action: &'a str,
}

enum NameAnswer {
    Named(String),
    Cancelled,
}

/// `copied` : ce que « + » copie. Rend le thème à activer, s'il vient d'être créé ou importé.
pub fn show(
    ctx: &Context,
    editing: &mut ThemeEditing,
    copied: (ThemeChoice, &[(Role, Rgb)]),
    language: Language,
) -> Option<(String, ThemeChoice)> {
    let texts = &language.texts().themes;
    let mut dialog = editing.dialog.take()?;
    let (question, name, renamed) = match &mut dialog {
        ThemeDialog::Delete { id } => {
            if show_delete(ctx, editing, id, language).is_none() {
                editing.dialog = Some(dialog);
            }
            return None;
        }
        ThemeDialog::New { name } => {
            let question = NameQuestion {
                title: &texts.create_title,
                help: &texts.create_help,
                action: &texts.create,
            };
            (question, name, None)
        }
        ThemeDialog::Import { name, .. } => {
            let question = NameQuestion {
                title: &texts.import_title,
                help: &texts.import_help,
                action: &texts.import_action,
            };
            (question, name, None)
        }
        ThemeDialog::Rename { id, name } => {
            let question = NameQuestion {
                title: &texts.rename_title,
                help: &texts.rename_help,
                action: &language.texts().common.rename,
            };
            (question, name, Some(&**id))
        }
    };
    let answer = ask_name(ctx, &question, name, renamed, &editing.themes, language);
    let name = match answer {
        None => {
            editing.dialog = Some(dialog);
            return None;
        }
        Some(NameAnswer::Cancelled) => return None,
        Some(NameAnswer::Named(name)) => name,
    };
    let (base, colors) = match dialog {
        ThemeDialog::Rename { id, .. } => {
            let result = editing.themes.rename(&id, name);
            editing.done(result);
            return None;
        }
        ThemeDialog::Import { theme, .. } => (theme.base, theme.colors),
        _ => (copied.0, copied.1.to_vec()),
    };
    let result = editing.themes.create(name, base, colors);
    editing.done(result).map(|id| (id, base))
}

/// RG-597 : un nom est obligatoire, et n'est pas déjà dans la liste. `renamed` : ce thème garde le sien.
fn ask_name(
    ctx: &Context,
    question: &NameQuestion<'_>,
    typed: &mut String,
    renamed: Option<&str>,
    themes: &Themes,
    language: Language,
) -> Option<NameAnswer> {
    let texts = language.texts();
    let find_problem = |typed: &str| {
        let name = typed.trim();
        let is_native = NativeTheme::ALL
            .iter()
            .any(|it| native_name(*it, &texts.settings).to_lowercase() == name.to_lowercase());
        if name.is_empty() {
            Some(&*texts.themes.name_needed)
        } else if is_native || themes.is_name_taken(name, renamed) {
            Some(&*texts.themes.name_taken)
        } else {
            None
        }
    };
    let problem = find_problem(typed);
    let buttons = [
        (true, question.action, problem),
        (false, &*texts.common.cancel, None),
    ];
    let mut is_entered = false;
    let choice = dialog::show_choices(ctx, question.title, WIDTH, buttons, false, |ui| {
        ui.label(question.help);
        let field = TextEdit::singleline(typed)
            .char_limit(MAX_NAME)
            .desired_width(f32::INFINITY);
        let response = line_field::add(ui, field);
        response
            .widget_info(|| WidgetInfo::labeled(WidgetRole::TextInput, true, &texts.themes.name));
        is_entered = response.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
        // Rien d'autre n'a le clavier : la fenêtre vient de s'ouvrir.
        if ui.memory(|memory| memory.focused().is_none()) {
            response.request_focus();
        }
        if !typed.trim().is_empty()
            && let Some(problem) = problem
        {
            message::warning(ui, problem);
        }
    });
    let is_confirmed = choice == Some(true) || (choice.is_none() && is_entered);
    if is_confirmed && find_problem(typed).is_none() {
        Some(NameAnswer::Named(typed.trim().to_owned()))
    } else if choice == Some(false) {
        Some(NameAnswer::Cancelled)
    } else {
        None
    }
}

/// Rend `None` tant que je n'ai pas répondu.
fn show_delete(
    ctx: &Context,
    editing: &mut ThemeEditing,
    id: &str,
    language: Language,
) -> Option<()> {
    let texts = language.texts();
    // Retiré entre-temps par « Actualiser ».
    let Some(theme) = editing.themes.get(id) else {
        return Some(());
    };
    let text = texts.themes.delete_text.replace("{name}", &theme.name);
    let buttons = [
        (true, &*texts.common.delete),
        (false, &*texts.common.cancel),
    ];
    let title = &texts.themes.delete_title;
    let is_confirmed = dialog::show_removal(ctx, title, buttons, false, |ui| {
        ui.label(text);
    })?;
    if is_confirmed && editing.themes.delete(id).is_err() {
        editing.files.problem = Some(FileProblem::NotDeleted);
    }
    Some(())
}
