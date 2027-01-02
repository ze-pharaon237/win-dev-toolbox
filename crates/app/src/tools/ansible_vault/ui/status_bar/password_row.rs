//! Le mot de passe : son champ, masqué, et le bouton pour l'afficher (RG-195), puis le vault ID, s'il y
//! en a un (RG-549).

use eframe::egui::{
    Align2, Id, Label, TextStyle, Ui, WidgetInfo, WidgetText,
    accesskit::Role,
    text::{LayoutJob, TextFormat},
    vec2,
};
use egui_phosphor::regular as icons;

use super::label_passwords;
use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::vault::password,
        texts::Texts,
        ui::{actions::Action, encrypted_block::too_long_message},
    },
    ui::components::{
        buttons::icon_button,
        messages::message,
        private_copy,
        text_field::{Options, TextField, one_line},
        top_bar,
    },
};

/// Au-delà, le vault ID est coupé.
const LABEL_WIDTH: f32 = 200.0;
/// Entre le bord du champ et « Mot de passe », comme pour ce qui est tapé.
const HINT_MARGIN: f32 = 8.0;

pub(in crate::tools::ansible_vault::ui) fn id() -> Id {
    Id::unique("vault_password")
}

/// Le champ masqué, dans toute la place qui reste. Son nom y est écrit tant qu'il est vide.
pub(super) fn show_field(
    ui: &mut Ui,
    options: Options<'_>,
    password: &mut TextField,
    is_shown: bool,
    texts: &Texts,
    actions: &mut Vec<Action>,
) {
    top_bar::field(ui, |ui| {
        let width = ui.available_width();
        let mut field = one_line(ui, width);
        let area = field.max_rect();
        let options = Options {
            is_single_line: true,
            is_masked: !is_shown,
            ..options
        };
        // RG-217 : affiché, le mot de passe se copie, et c'est un secret aussi.
        let (change, copied) = private_copy::catch(&mut field, |ui| password.show(ui, &options));
        actions.extend(change.map(Action::Followed));
        actions.extend(copied.map(Action::CopySecret));
        if password.text().is_empty() {
            let at = area.left_center() + vec2(HINT_MARGIN, 0.0);
            let font = TextStyle::Body.resolve(ui.style());
            let color = ui.visuals().weak_text_color();
            ui.painter()
                .text(at, Align2::LEFT_CENTER, &texts.password, font, color);
        }
    });
}

/// RG-195
pub(super) fn show_eye(ui: &mut Ui, is_shown: &mut bool, texts: &Texts) {
    let (icon, text) = if *is_shown {
        (icons::EYE_SLASH, &texts.hide_password)
    } else {
        (icons::EYE, &texts.show_password)
    };
    if icon_button::show(ui, icon, text, None, true) {
        *is_shown = !*is_shown;
    }
}

/// RG-195, RG-203
pub(super) fn show_messages(ui: &mut Ui, password: &TextField, limit: usize, texts: &Texts) {
    too_long_message(ui, password, limit, texts);
    if password::has_outer_space(password.text()) {
        message::warning(ui, &texts.outer_space);
    }
}

impl VaultTool {
    /// RG-549 : celle du seul mot de passe affiché, vide s'il n'y en a pas.
    fn single_label(&self) -> &str {
        match &self.label_passwords[..] {
            [row] => &row.name,
            _ => &self.label,
        }
    }

    /// Le mot de passe d'un vault seul, ou celui de toutes les valeurs d'un YAML (RG-511, RG-719).
    fn single_password(&mut self) -> (Id, &mut TextField, &mut bool) {
        match &mut self.label_passwords[..] {
            [row] => (
                label_passwords::id(&row.name),
                &mut row.field,
                &mut row.is_shown,
            ),
            _ => (id(), &mut self.password, &mut self.is_password_shown),
        }
    }

    /// Le champ, dans la place qui reste.
    pub(super) fn show_password(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let limit = self.settings.text_limit();
        let (id, field, is_shown) = self.single_password();
        let title = ui.weak(icons::KEY);
        title.widget_info(|| WidgetInfo::labeled(Role::Label, true, &texts.password));
        let options = Options::new(id, title.id, &texts.password, texts.fields(), limit);
        show_field(ui, options, field, *is_shown, texts, actions);
    }

    /// À droite du champ : l'œil, puis le vault ID s'il existe.
    pub(super) fn show_eye_and_label(&mut self, ui: &mut Ui, texts: &Texts) {
        let (_, _, is_shown) = self.single_password();
        show_eye(ui, is_shown, texts);
        let label = self.single_label();
        if !label.is_empty() {
            top_bar::separator(ui);
            show_vault_id(ui, label, texts);
        }
    }

    /// Sous la ligne du mot de passe.
    pub(super) fn show_password_messages(&self, ui: &mut Ui, texts: &Texts) {
        let limit = self.settings.text_limit();
        let [row] = &self.label_passwords[..] else {
            show_messages(ui, &self.password, limit, texts);
            return;
        };
        show_messages(ui, &row.field, limit, texts);
        if self.ignores_password(0) {
            message::warning(ui, &texts.ignored_only_password);
        }
    }

    /// RG-218
    pub(in crate::tools::ansible_vault::ui) fn show_copy_warning(
        &self,
        ui: &mut Ui,
        texts: &Texts,
    ) {
        if self.is_copy_ordinary {
            message::warning(ui, &texts.ordinary_copy);
        }
    }
}

/// « Vault ID » en gris, puis son nom. Il vient du vault : il peut être très long.
fn show_vault_id(ui: &mut Ui, name: &str, texts: &Texts) {
    let font = TextStyle::Body.resolve(ui.style());
    let (weak, normal) = (ui.visuals().weak_text_color(), ui.visuals().text_color());
    let mut text = LayoutJob::default();
    let before = texts.vault_id.replace("{name}", "");
    text.append(&before, 0.0, TextFormat::simple(font.clone(), weak));
    text.append(name, 0.0, TextFormat::simple(font, normal));
    ui.scope(|ui| {
        ui.set_max_width(LABEL_WIDTH);
        ui.add(Label::new(WidgetText::from(text)).truncate());
    });
}
