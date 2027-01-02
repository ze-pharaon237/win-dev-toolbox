//! Les mots de passe des valeurs d'un YAML : une ligne par étiquette de vault ID (RG-209, RG-228).

use eframe::egui::{
    Align, Id, Label, Layout, RichText, ScrollArea, Sense, StrokeKind, Ui, UiBuilder, WidgetInfo,
    accesskit::Role, vec2,
};
use egui_phosphor::regular as icons;

use super::password_row;
use crate::{
    tools::ansible_vault::{VaultTool, texts::Texts, ui::actions::Action},
    ui::{
        components::{
            messages::message,
            sides::{self, Side},
            text_field::{Options, TextField, line_height},
            top_bar,
        },
        style, theme,
    },
};

/// RG-735 : trois champs par ligne à partir de cette largeur, sinon deux.
const THREE_COLUMNS_WIDTH: f32 = 900.0;
/// Au-delà, les lignes défilent : les blocs gardent leur place.
const MAX_ROWS: f32 = 3.0;
/// La part du champ que le vault ID peut prendre.
const NAME_PART: f32 = 0.45;
const PADDING: f32 = 8.0;
const RADIUS: u8 = 6;

/// Le champ d'une étiquette.
#[derive(Default)]
pub struct LabelPassword {
    /// Celui de l'étiquette, vide s'il n'y en a pas.
    pub name: String,
    pub count: usize,
    pub field: TextField,
    /// RG-195
    pub is_shown: bool,
}

pub(in crate::tools::ansible_vault::ui) fn id(name: &str) -> Id {
    Id::unique("vault_label_password").with(name)
}

impl VaultTool {
    /// Dans l'ordre des étiquettes de la liste.
    pub(in crate::tools::ansible_vault::ui) fn typed_passwords(&self) -> Vec<String> {
        let fields = self.label_passwords.iter();
        fields.map(|row| row.field.text().to_owned()).collect()
    }

    /// RG-214
    pub(super) fn ignores_password(&self, index: usize) -> bool {
        self.is_up_to_date()
            && self.list.as_ref().is_some_and(|list| {
                let typed = self.label_passwords[index].field.text();
                list.ignores(index, typed)
            })
    }

    /// RG-735, RG-736
    pub(super) fn show_label_passwords(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let gap = ui.spacing().item_spacing;
        let columns = if ui.available_width() >= THREE_COLUMNS_WIDTH {
            3
        } else {
            2
        };
        let width = (ui.available_width() - gap.x * (columns - 1) as f32) / columns as f32;
        ScrollArea::vertical()
            .id_salt("label_passwords")
            .auto_shrink([false, true])
            .min_scrolled_height(0.0)
            .max_height(MAX_ROWS * (line_height(ui) + gap.y))
            .show(ui, |ui| {
                let count = self.label_passwords.len();
                for first in (0..count).step_by(columns) {
                    ui.horizontal(|ui| {
                        for index in first..count.min(first + columns) {
                            // Sans cela, egui confondrait les champs entre eux.
                            ui.push_id(index, |ui| {
                                self.show_label_password(ui, index, width, texts, actions);
                            });
                        }
                    });
                }
            });
        let limit = self.settings.text_limit();
        for (index, row) in self.label_passwords.iter().enumerate() {
            let name = texts.label(&row.name);
            password_row::show_messages(ui, &row.field, limit, texts);
            if self.ignores_password(index) {
                message::warning(ui, &texts.ignored_password.replace("{name}", name));
            }
            if matches!(self.password_state(index), PasswordState::OpensNothing) {
                message::error(ui, &texts.useless_password.replace("{name}", name));
            }
        }
    }

    fn password_state(&self, index: usize) -> PasswordState {
        if self.label_passwords[index].field.is_blank() {
            return PasswordState::Missing;
        }
        let list = self.list.as_ref().filter(|_| self.is_up_to_date());
        match list.map(|list| list.opened_of(index)) {
            None => PasswordState::Unknown,
            Some((0, _)) => PasswordState::OpensNothing,
            Some((opened, total)) => PasswordState::Opens(opened, total),
        }
    }

    /// Le vault ID et son nombre de valeurs, le mot de passe, son état et l'œil, dans un seul champ.
    fn show_label_password(
        &mut self,
        ui: &mut Ui,
        index: usize,
        width: f32,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let state = self.password_state(index);
        let limit = self.settings.text_limit();
        let row = &mut self.label_passwords[index];
        let name = texts.label(&row.name);
        let title_text = texts.password_of.replace("{name}", name);
        let size = vec2(width, line_height(ui));
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        let visuals = ui.visuals();
        let (fill, edge) = (visuals.extreme_bg_color, visuals.widgets.active.bg_stroke);
        ui.painter().rect_filled(area, RADIUS, fill);
        if ui.memory(|memory| memory.has_focus(id(&row.name))) {
            ui.painter()
                .rect_stroke(area, RADIUS, edge, StrokeKind::Inside);
        }
        let inside = UiBuilder::new()
            .max_rect(area.shrink2(vec2(PADDING, 0.0)))
            .layout(Layout::left_to_right(Align::Center));
        let ui = &mut ui.new_child(inside);
        let title = ui.scope(|ui| {
            ui.set_max_width(width * NAME_PART);
            let text = format!("{name} ({})", row.count);
            ui.add(Label::new(text).truncate()).id
        });
        top_bar::separator(ui);
        sides::show(ui, |ui, side| match side {
            Side::Left => {
                let (id, fields) = (id(&row.name), texts.fields());
                let options = Options::new(id, title.inner, &title_text, fields, limit);
                let is_shown = row.is_shown;
                password_row::show_field(ui, options, &mut row.field, is_shown, texts, actions);
            }
            Side::Right => {
                state.show(ui, texts);
                password_row::show_eye(ui, &mut row.is_shown, texts);
            }
        });
    }
}

/// RG-736 : ce que ce mot de passe ouvre.
enum PasswordState {
    Missing,
    /// Le calcul n'est pas fini.
    Unknown,
    OpensNothing,
    /// Combien de valeurs, sur combien.
    Opens(usize, usize),
}

impl PasswordState {
    fn show(&self, ui: &mut Ui, texts: &Texts) {
        let visuals = ui.visuals();
        let weak = visuals.weak_text_color();
        let (icon, color, text) = match *self {
            Self::Missing => (icons::CIRCLE_DASHED, weak, texts.missing_password.clone()),
            Self::Unknown => (icons::CIRCLE_DASHED, weak, texts.typing.clone()),
            Self::OpensNothing => (
                icons::X_CIRCLE,
                visuals.error_fg_color,
                texts.wrong_password.clone(),
            ),
            Self::Opens(opened, total) if opened < total => (
                icons::WARNING_CIRCLE,
                visuals.warn_fg_color,
                texts.opened_values(opened, total),
            ),
            Self::Opens(opened, total) => (
                icons::CHECK_CIRCLE,
                theme::success(visuals),
                texts.opened_values(opened, total),
            ),
        };
        let mut icon = RichText::new(icon).color(color);
        if !matches!(self, Self::Missing | Self::Unknown) {
            icon = icon.family(style::filled_icons());
        }
        let response = ui.label(icon);
        response.widget_info(|| WidgetInfo::labeled(Role::Label, true, &text));
        response.on_hover_text(text);
    }
}
