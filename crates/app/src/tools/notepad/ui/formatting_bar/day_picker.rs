//! Le petit calendrier de « Choisir une date » (RG-380), à la souris et au clavier (RG-389).

use chrono::{Datelike as _, Days, Months, NaiveDate};
use eframe::egui::{
    Align, Button, Grid, Key, Layout, Popup, PopupCloseBehavior, Response, Stroke, Ui, WidgetInfo,
    accesskit::Role, vec2,
};
use egui_phosphor::regular as icons;

use super::bar_menu::take_keys;
use crate::{tools::notepad::texts::Texts, ui::components::buttons::icon_button};

const WEEK: u64 = 7;
const DAYS: f32 = 7.0;
const CELL: f32 = 30.0;
const GAP: f32 = 2.0;
/// Celle de la grille. Sans elle, la bulle prendrait toute la place libre.
const WIDTH: f32 = DAYS * CELL + (DAYS - 1.0) * GAP;

pub enum Picked {
    Day(NaiveDate),
    Closed,
}

/// `marked` : le jour encadré, que les flèches déplacent.
pub fn show(
    ui: &Ui,
    anchor: &Response,
    texts: &Texts,
    marked: &mut NaiveDate,
    today: NaiveDate,
) -> Option<Picked> {
    let mut picked = None;
    for key in take_keys(ui) {
        let day = *marked;
        let moved = match key {
            Key::ArrowLeft => day.checked_sub_days(Days::new(1)),
            Key::ArrowRight => day.checked_add_days(Days::new(1)),
            Key::ArrowUp => day.checked_sub_days(Days::new(WEEK)),
            Key::ArrowDown => day.checked_add_days(Days::new(WEEK)),
            Key::PageUp => day.checked_sub_months(Months::new(1)),
            Key::PageDown => day.checked_add_months(Months::new(1)),
            Key::Enter => {
                picked = Some(Picked::Day(day));
                None
            }
            Key::Escape => {
                picked = Some(Picked::Closed);
                None
            }
            _ => None,
        };
        *marked = moved.unwrap_or(day);
    }
    let popup = Popup::from_response(anchor)
        .id(anchor.id.with("day_picker"))
        .open(true)
        .close_behavior(PopupCloseBehavior::IgnoreClicks);
    let shown = popup.show(|ui| {
        ui.set_width(WIDTH);
        show_month_bar(ui, texts, marked);
        if let Some(day) = show_days(ui, texts, *marked, today) {
            picked = Some(Picked::Day(day));
        }
    });
    let is_outside = shown.is_some_and(|shown| shown.response.clicked_elsewhere());
    if is_outside && picked.is_none() {
        picked = Some(Picked::Closed);
    }
    picked
}

fn show_month_bar(ui: &mut Ui, texts: &Texts, marked: &mut NaiveDate) {
    ui.horizontal(|ui| {
        if icon_button::show(ui, icons::CARET_LEFT, &texts.previous_month, None, true) {
            *marked = marked.checked_sub_months(Months::new(1)).unwrap_or(*marked);
        }
        ui.label(texts.month_title(*marked));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button::show(ui, icons::CARET_RIGHT, &texts.next_month, None, true) {
                *marked = marked.checked_add_months(Months::new(1)).unwrap_or(*marked);
            }
        });
    });
}

/// Six semaines, pour que la bulle garde sa taille d'un mois à l'autre. Elles commencent un lundi.
fn show_days(ui: &mut Ui, texts: &Texts, marked: NaiveDate, today: NaiveDate) -> Option<NaiveDate> {
    let first = marked.with_day(1)?;
    let before = Days::new(u64::from(first.weekday().num_days_from_monday()));
    let mut day = first.checked_sub_days(before)?;
    let mut clicked = None;
    // Le nombre est centré dans sa case : une marge élargirait la case.
    ui.spacing_mut().button_padding.x = 0.0;
    Grid::new("day_picker")
        .spacing([GAP, GAP])
        .min_col_width(CELL)
        .min_row_height(CELL)
        .show(ui, |ui| {
            for name in &texts.weekdays {
                let short: String = name.chars().take(2).collect();
                ui.vertical_centered(|ui| ui.weak(short));
            }
            ui.end_row();
            for _ in 0..6 {
                for _ in 0..WEEK {
                    if show_day(ui, texts, day, marked, today) {
                        clicked = Some(day);
                    }
                    day = day.succ_opt().unwrap_or(day);
                }
                ui.end_row();
            }
        });
    clicked
}

fn show_day(
    ui: &mut Ui,
    texts: &Texts,
    day: NaiveDate,
    marked: NaiveDate,
    today: NaiveDate,
) -> bool {
    let visuals = ui.visuals();
    let color = if day.month() == marked.month() {
        visuals.text_color()
    } else {
        visuals.weak_text_color()
    };
    let text = eframe::egui::RichText::new(day.day().to_string()).color(color);
    let mut button = Button::new(text).min_size(vec2(CELL, CELL)).small();
    if day == marked {
        button = button.stroke(Stroke::new(1.5, visuals.selection.bg_fill));
    } else if day != today {
        button = button.frame_when_inactive(false);
    }
    let response = ui.add(button);
    let name = texts.day_title(day);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &name));
    response.clicked()
}
