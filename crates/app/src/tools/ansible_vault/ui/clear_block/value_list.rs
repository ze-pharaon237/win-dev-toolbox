//! « Clair » pour toutes les valeurs d'un YAML : la liste ou le YAML, puis la valeur ouverte (F-45,
//! RG-204, RG-206, RG-208, RG-215, RG-226).

use eframe::egui::{
    Align, CursorIcon, Id, Label, Layout, Rect, RichText, ScrollArea, Sense, StrokeKind, TextStyle,
    Ui, UiBuilder, WidgetInfo,
    accesskit::Role,
    text::{LayoutJob, TextFormat},
    vec2,
};
use egui_phosphor::regular as icons;

use crate::{
    tools::ansible_vault::{
        VaultTool,
        domain::{settings::View, yaml::value_list::List},
        texts::Texts,
        ui::{actions::Action, vault_colors},
    },
    ui::components::{
        block,
        buttons::{block_buttons::copy_button, icon_button},
        grouped_choice,
        messages::{field_messages::bottom_messages, message},
    },
};

/// La part du nom dans la place partagée avec la valeur.
const NAME_SHARE: f32 = 0.38;
const GAP: f32 = 8.0;
/// Le trait à gauche de la valeur ouverte.
const MARK_WIDTH: f32 = 3.0;
/// Au-delà, le début d'une valeur ne tiendrait pas à l'écran.
const PREVIEW_LENGTH: usize = 200;

impl VaultTool {
    pub(super) fn show_values(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let Some(list) = &self.list else {
            return;
        };
        // RG-221
        let can_copy = self.is_up_to_date() && list.opened_count() > 0;
        let closed = list.closed_count();
        let has_message = can_copy && closed > 0;
        let selected = self.selected.filter(|_| self.settings.view == View::List);
        let (list_area, value_area) = if selected.is_some() {
            let id = Id::unique("vault_values");
            let [list_area, value_area] = self.value_rows.show(ui, id, area);
            (list_area, Some(value_area))
        } else {
            (area, None)
        };
        let mut copies_all = false;
        block::frame(ui, list_area, &texts.clear_text, |ui| {
            // RG-737
            let left = |ui: &mut Ui| {
                let title = block::title(ui, &texts.clear_text);
                self.show_views(ui, texts, actions);
                title
            };
            let title = block::title_line(ui, left, |ui| {
                copies_all = icon_button::show(ui, icons::COPY, &texts.copy_all, None, can_copy);
            });
            bottom_messages(ui, has_message, |ui| {
                message::warning(ui, &texts.closed_values(closed));
            });
            match self.settings.view {
                View::List => self.show_list(ui, texts, actions),
                View::Yaml => self.show_clear_yaml(ui, title, texts, actions),
            }
        });
        if copies_all {
            actions.push(Action::CopyAll);
        }
        if let (Some(area), Some(title)) = (value_area, self.selected_title(texts)) {
            self.show_clear_field(ui, area, &title, texts, actions);
        }
    }

    /// RG-215
    fn show_views(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let choices = [
            (View::List, texts.list.as_str()),
            (View::Yaml, texts.yaml.as_str()),
        ];
        let chosen = grouped_choice::show(ui, self.settings.view, &choices, true);
        actions.extend(chosen.map(Action::View));
    }

    fn selected_title(&self, texts: &Texts) -> Option<String> {
        let entry = self.list.as_ref()?.document.entries.get(self.selected?)?;
        let title = texts.value_title.replace("{line}", &entry.line.to_string());
        // Le nom en dernier : il peut contenir n'importe quoi.
        Some(title.replace("{name}", name_of(&entry.name, texts)))
    }

    /// Seules les lignes visibles sont dessinées : des milliers de valeurs restent fluides.
    fn show_list(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let Some(list) = &self.list else {
            return;
        };
        let font = TextStyle::Monospace.resolve(ui.style());
        let letter = ui.fonts_mut(|fonts| fonts.glyph_width(&font, '0'));
        let last = list.document.entries.last().map_or(0, |entry| entry.line);
        let numbers = last.to_string().len() as f32 * letter;
        let height = ui.spacing().interact_size.y;
        let can_copy = self.is_up_to_date();
        ScrollArea::vertical()
            .id_salt("values")
            .auto_shrink(false)
            .min_scrolled_height(0.0)
            .show_rows(ui, height, list.len(), |ui, visible| {
                for index in visible {
                    ui.push_id(index, |ui| {
                        let row = Row {
                            index,
                            numbers,
                            is_selected: self.selected == Some(index),
                            can_copy,
                        };
                        row.show(ui, list, texts, actions);
                    });
                }
            });
    }
}

fn name_of<'a>(name: &'a str, texts: &'a Texts) -> &'a str {
    if name.is_empty() {
        &texts.unnamed
    } else {
        name
    }
}

struct Row {
    index: usize,
    /// La largeur des numéros de ligne.
    numbers: f32,
    is_selected: bool,
    can_copy: bool,
}

impl Row {
    fn show(&self, ui: &mut Ui, list: &List, texts: &Texts, actions: &mut Vec<Action>) {
        let entry = &list.document.entries[self.index];
        let name = name_of(&entry.name, texts);
        let size = vec2(ui.available_width(), ui.spacing().interact_size.y);
        let (area, response) = ui.allocate_exact_size(size, Sense::click());
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, self.is_selected, name));
        if response.clicked() {
            actions.push(Action::Select(self.index));
        }
        let visuals = ui.visuals();
        let radius = visuals.widgets.inactive.corner_radius;
        if self.is_selected || response.hovered() {
            let color = visuals.widgets.hovered.weak_bg_fill;
            ui.painter().rect_filled(area, radius, color);
        }
        if self.is_selected {
            // RG-546 : pas de fond bleu, où les couleurs seraient illisibles.
            let mark = Rect::from_min_size(area.min, vec2(MARK_WIDTH, area.height()));
            ui.painter()
                .rect_filled(mark, radius, visuals.selection.bg_fill);
        }
        if response.has_focus() {
            let stroke = visuals.widgets.active.bg_stroke;
            ui.painter()
                .rect_stroke(area, radius, stroke, StrokeKind::Inside);
        }
        let inside = area.shrink2(vec2(GAP / 2.0, 0.0));
        let layout = Layout::right_to_left(Align::Center);
        ui.scope_builder(UiBuilder::new().max_rect(inside).layout(layout), |ui| {
            // Le bouton d'abord : le reste a la place qui reste.
            let text = list.text(self.index);
            let can_copy = self.can_copy && text.is_some();
            if copy_button(ui, texts.fields(), name, can_copy) {
                actions.extend(text.map(|text| Action::CopySecret(text.to_owned())));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                let number = RichText::new(entry.line.to_string()).monospace().weak();
                cell(
                    ui,
                    self.numbers,
                    Layout::right_to_left(Align::Center),
                    number,
                );
                let width = (ui.available_width() * NAME_SHARE).max(0.0);
                cell(
                    ui,
                    width,
                    Layout::left_to_right(Align::Center),
                    RichText::new(name).color(vault_colors::name(ui.visuals())),
                );
                show_value(ui, list, self.index, texts);
            });
        });
    }
}

/// Un texte coupé à la largeur de sa colonne. Le clic va à la ligne entière.
fn cell(ui: &mut Ui, width: f32, layout: Layout, text: RichText) {
    let size = vec2(width, ui.available_height());
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.set_min_width(width);
        ui.add(Label::new(text).selectable(false).truncate());
    });
}

/// Le début de la valeur, ou pourquoi elle n'est pas affichée (RG-206).
fn show_value(ui: &mut Ui, list: &List, index: usize, texts: &Texts) {
    let text = if let Some(problem) = list.problem(index) {
        let color = ui.visuals().error_fg_color;
        RichText::new(format!("{} {}", icons::X_CIRCLE, texts.problem(problem))).color(color)
    } else if let Some(size) = list.binary_size(index) {
        let size = texts.fields().size(size);
        RichText::new(texts.binary.replace("{size}", &size)).weak()
    } else if let Some(text) = list.text(index) {
        if list.holds_a_vault(index) {
            let color = ui.visuals().warn_fg_color;
            let text = &texts.value_already_a_vault;
            RichText::new(format!("{} {text}", icons::WARNING)).color(color)
        } else if text.is_empty() {
            RichText::new(&texts.empty_value).weak()
        } else {
            ui.add(Label::new(preview(ui, text)).selectable(false).truncate());
            return;
        }
    } else {
        RichText::new(&texts.missing_password).weak()
    };
    ui.add(Label::new(text).selectable(false).truncate());
}

/// La première ligne, avec une marque s'il y en a d'autres.
fn preview(ui: &Ui, text: &str) -> LayoutJob {
    let line = text.lines().next().unwrap_or_default();
    let start: String = line.chars().take(PREVIEW_LENGTH).collect();
    let format = |style: TextStyle, color| TextFormat::simple(style.resolve(ui.style()), color);
    let color = vault_colors::value(ui.visuals());
    let mut job = LayoutJob::default();
    job.append(&start, 0.0, format(TextStyle::Monospace, color));
    if line.len() < text.len() {
        // La police à largeur fixe n'a pas les icônes.
        let weak = ui.visuals().weak_text_color();
        let icon = icons::ARROW_ELBOW_DOWN_LEFT;
        job.append(icon, GAP, format(TextStyle::Body, weak));
    }
    job
}
