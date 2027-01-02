//! Les deux tableaux de l'onglet « Styles » (RG-746) : les accordéons et citations (RG-677), puis les titres
//! (RG-690).

use eframe::egui::{ComboBox, Label, Rangef, Ui, WidgetInfo, accesskit::Role, text::LayoutJob};

use crate::{
    tools::notepad::{
        NotepadTool,
        domain::text::style::{Size, Style},
        texts::Texts,
        ui::{formatting_bar::formatted, heading_bar},
    },
    ui::components::{buttons::checkbox, dropdown, settings::setting_table::SettingTable},
};

/// Celle de la liste des tailles.
const SIZE_WIDTH: f32 = 92.0;
/// Assez courte pour ne pas ressembler au trait qui sépare deux lignes.
const BAR_WIDTH: f32 = 120.0;

impl NotepadTool {
    pub(super) fn show_style_table(&mut self, ui: &mut Ui, texts: &Texts) {
        let titles = [
            &*texts.size,
            &texts.bold,
            &texts.italic,
            &texts.underline,
            &texts.strike,
        ];
        let columns = titles.map(|title| {
            let least = if title == texts.size { SIZE_WIDTH } else { 0.0 };
            (title, least)
        });
        let table = SettingTable::start(ui, &texts.element, &columns);
        let styles = &mut self.settings.default_styles;
        for (name, style) in [
            (&texts.accordion, &mut styles.accordion),
            (&texts.day_accordion, &mut styles.day),
            (&texts.quote, &mut styles.quote),
        ] {
            let shown = formatted(ui, name, style.style());
            let show_cell = |ui: &mut Ui, column: usize| {
                let is_checked = match column {
                    0 => return show_sizes(ui, texts, name, &mut style.size),
                    1 => &mut style.bold,
                    2 => &mut style.italic,
                    3 => &mut style.underline,
                    _ => &mut style.strike,
                };
                checkbox::show_alone(ui, is_checked, &cell_name(titles[column], name));
            };
            table.row(ui, |ui| show_name(ui, shown, false), show_cell);
        }
    }

    pub(super) fn show_title_table(&mut self, ui: &mut Ui, texts: &Texts) {
        let titles = [&*texts.bold, &texts.title_bar];
        let columns = titles.map(|title| (title, 0.0));
        let table = SettingTable::start(ui, &texts.title_level, &columns);
        let looks = self.settings.titles.all_mut();
        for (size, look) in Size::TITLES.into_iter().zip(looks) {
            let style = Style {
                size,
                bold: look.bold,
                ..Style::default()
            };
            let name = texts.size_name(size);
            let (shown, has_bar) = (formatted(ui, name, style), look.bar);
            let show_cell = |ui: &mut Ui, column: usize| {
                let is_checked = match column {
                    0 => &mut look.bold,
                    _ => &mut look.bar,
                };
                checkbox::show_alone(ui, is_checked, &cell_name(titles[column], name));
            };
            table.row(ui, |ui| show_name(ui, shown, has_bar), show_cell);
        }
    }
}

/// Pour un lecteur d'écran, qui ne voit pas la colonne.
fn cell_name(column: &str, row: &str) -> String {
    format!("{column} : {row}")
}

/// Le nom d'une ligne, avec l'aspect qu'elle règle.
fn show_name(ui: &mut Ui, name: LayoutJob, has_bar: bool) {
    let label = ui.add(Label::new(name).truncate());
    if has_bar {
        let left = label.rect.left();
        let across = Rangef::new(left, (left + BAR_WIDTH).min(ui.max_rect().right()));
        let bottom = label.rect.bottom();
        heading_bar::paint(ui.painter(), ui.visuals(), across, bottom, 1.0);
    }
}

fn show_sizes(ui: &mut Ui, texts: &Texts, name: &str, current: &mut Size) {
    // Au milieu, comme les cases.
    ui.add_space((ui.available_width() - SIZE_WIDTH) / 2.0);
    let list = ComboBox::from_id_salt(name)
        .width(SIZE_WIDTH)
        .selected_text(texts.size_name(*current));
    let list = dropdown::show(ui, list, |ui| {
        for size in Size::ALL {
            ui.selectable_value(current, size, texts.size_name(size));
        }
    });
    let info = || WidgetInfo::labeled(Role::ComboBox, true, name);
    list.response.widget_info(info);
}
