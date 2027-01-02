//! Un sélecteur de nombre : `−`, la valeur et `+` dans un seul cadre, puis l'unité (RG-696).

use std::{ops::RangeInclusive, time::Duration};

use eframe::egui::{
    Align, Align2, CursorIcon, FontId, Frame, Id, Key, Layout, Margin, Rect, Response, Sense,
    StrokeKind, TextEdit, Ui, UiBuilder, WidgetInfo, accesskit::Role, pos2, text::CCursorRange,
    text_edit::TextEditState, vec2,
};
use egui_phosphor::regular as icons;

#[cfg(test)]
#[path = "number_picker_test.rs"]
mod number_picker_test;

const HEIGHT: f32 = 34.0;
const BUTTON_WIDTH: f32 = 32.0;
const VALUE_WIDTH: f32 = 46.0;
const RADIUS: u8 = 7;
/// Le fond d'un bouton sous la souris : entre lui et le cadre, puis ses coins.
const INSET: f32 = 3.0;
const BUTTON_RADIUS: u8 = 5;
const ICON_SIZE: f32 = 15.0;
/// Ce qui reste de la couleur d'un bouton arrivé à sa limite.
const DISABLED: f32 = 0.4;
/// Un bouton gardé appuyé, en secondes : avant de répéter, puis entre deux pas.
const FIRST_PAUSE: f64 = 0.4;
const NEXT_PAUSE: f64 = 0.07;
/// Assez pour dépasser toutes les limites, et trop peu pour dépasser un `i64`.
const MOST_CHARS: usize = 12;

pub struct NumberPicker<'a> {
    pub value: u32,
    pub limits: RangeInclusive<u32>,
    pub step: u32,
    /// Pour 1, puis pour les autres nombres.
    pub units: [&'a str; 2],
    /// Les noms de `−` et de `+`, au survol et pour un lecteur d'écran.
    pub less: &'a str,
    pub more: &'a str,
}

/// Un bouton gardé appuyé. La valeur défile à l'écran, et n'est rendue qu'au relâchement : une durée plus
/// courte supprime des journaux, et un zoom déplacerait le bouton sous la souris.
#[derive(Clone, Copy)]
struct Held {
    value: u32,
    /// L'heure du prochain pas.
    next: f64,
}

/// Ce qui est écrit dans le champ.
#[derive(Default)]
struct Typed {
    /// Vide si rien n'a changé, ou si ce n'est pas un nombre.
    number: Option<u32>,
    /// La saisie est terminée, et validée.
    is_done: bool,
}

impl NumberPicker<'_> {
    /// À appeler de droite à gauche, dans une ligne de réglage. `name` : celui du réglage, pour un lecteur
    /// d'écran. Rend la nouvelle valeur, si elle change.
    pub fn show(self, ui: &mut Ui, name: &str) -> Option<u32> {
        let id = ui.make_persistent_id(name);
        let held: Option<Held> = ui.data(|data| data.get_temp(id));
        let shown = held.map_or(self.value, |held| held.value);
        ui.weak(self.units[usize::from(shown != 1)]);

        let size = vec2(2.0 * BUTTON_WIDTH + VALUE_WIDTH, HEIGHT);
        let (area, _) = ui.allocate_exact_size(size, Sense::hover());
        let fill = ui.visuals().extreme_bg_color;
        ui.painter().rect_filled(area, RADIUS, fill);

        let (least, most) = (*self.limits.start(), *self.limits.end());
        let button = vec2(BUTTON_WIDTH, HEIGHT);
        let left = Rect::from_min_size(area.min, button);
        let right = Rect::from_min_size(pos2(area.right() - BUTTON_WIDTH, area.top()), button);
        let middle = Rect::from_min_max(left.right_top(), right.left_bottom());
        // Dans l'ordre de l'écran, que la touche Tab suit.
        let (is_over, icon) = (shown > least, icons::MINUS);
        let less = show_button(ui, left, id.with("less"), icon, self.less, is_over);
        let label = format!("{name} ({})", self.units[1]);
        let typed = self.show_field(ui, middle, id.with("typed"), &label, shown);
        let (is_under, icon) = (shown < most, icons::PLUS);
        let more = show_button(ui, right, id.with("more"), icon, self.more, is_under);

        // Un clic sur un bouton part du nombre saisi, même si le champ n'a pas encore rendu le clavier.
        let from = typed.number.unwrap_or(shown);
        let stepped = [
            (less, from.saturating_sub(self.step)),
            (more, from.saturating_add(self.step)),
        ];
        let stepped = stepped.map(|(button, wanted)| (button, wanted.clamp(least, most)));
        let clicked = follow_buttons(ui, id, held, stepped);
        let typed = typed.number.filter(|_| typed.is_done);
        clicked.or(typed).filter(|value| *value != self.value)
    }

    /// La valeur, que l'on peut taper.
    fn show_field(&self, ui: &mut Ui, place: Rect, id: Id, label: &str, shown: u32) -> Typed {
        let typed: Option<String> = ui.data_mut(|data| data.remove_temp(id));
        let is_typing = typed.is_some();
        let mut text = typed.unwrap_or_else(|| shown.to_string());
        let field = TextEdit::singleline(&mut text)
            .id(id)
            .char_limit(MOST_CHARS)
            .frame(Frame::NONE)
            .margin(Margin::ZERO)
            .align(Align2::CENTER_CENTER)
            .desired_width(place.width())
            .min_size(place.size());
        let inside = UiBuilder::new()
            .max_rect(place)
            .layout(Layout::left_to_right(Align::Center));
        let response = ui.new_child(inside).add(field);
        response.widget_info(|| WidgetInfo {
            value: Some(f64::from(shown)),
            ..WidgetInfo::labeled(Role::SpinButton, ui.is_enabled(), label)
        });
        if response.gained_focus()
            && let Some(mut state) = TextEditState::load(ui.ctx(), id)
        {
            // Le premier chiffre tapé remplace le nombre.
            let all = CCursorRange::select_all_str(&text);
            state.cursor.set_char_range(Some(all));
            state.store(ui.ctx(), id);
        }
        if response.has_focus() {
            let edge = ui.visuals().widgets.active.bg_stroke;
            let inside = StrokeKind::Inside;
            ui.painter().rect_stroke(place, RADIUS, edge, inside);
            ui.data_mut(|data| data.insert_temp(id, text.clone()));
        } else if !is_typing || ui.input(|input| input.key_pressed(Key::Escape)) {
            return Typed::default();
        }
        // Une valeur hors limites, écrite à la main dans le fichier, reste si je n'y touche pas.
        let has_changed = text != self.value.to_string();
        Typed {
            number: read(&text, &self.limits).filter(|_| has_changed),
            is_done: response.lost_focus(),
        }
    }
}

/// RG-696 : la limite la plus proche, ou rien si ce n'est pas un nombre.
fn read(text: &str, limits: &RangeInclusive<u32>) -> Option<u32> {
    let number: i64 = text.trim().parse().ok()?;
    let number = number.clamp((*limits.start()).into(), (*limits.end()).into());
    u32::try_from(number).ok()
}

/// Un clic, ou un bouton gardé appuyé. Chaque bouton vient avec la valeur de son prochain pas.
fn follow_buttons(
    ui: &Ui,
    id: Id,
    held: Option<Held>,
    buttons: [(Response, u32); 2],
) -> Option<u32> {
    let (now, is_primary) = ui.input(|input| (input.time, input.pointer.primary_down()));
    let mut clicked = None;
    for (button, wanted) in buttons {
        if button.is_pointer_button_down_on() && is_primary {
            // À la limite, le bouton est désactivé : il n'y a plus rien à attendre.
            if !button.sense.senses_click() {
                return None;
            }
            match held {
                Some(held) if now < held.next => {
                    let wait = Duration::from_secs_f64(held.next - now);
                    ui.ctx().request_repaint_after(wait);
                }
                _ => {
                    let pause = held.map_or(FIRST_PAUSE, |_| NEXT_PAUSE);
                    let next = Held {
                        value: wanted,
                        next: now + pause,
                    };
                    ui.data_mut(|data| data.insert_temp(id, next));
                    // Tout de suite : je relâche en voyant la valeur, et non celle d'avant.
                    ui.ctx().request_repaint();
                }
            }
            return None;
        }
        if button.clicked() {
            clicked = Some(wanted);
        }
    }
    let released = held.map(|held| held.value);
    if released.is_some() {
        ui.data_mut(|data| data.remove::<Held>(id));
    }
    released.or(clicked)
}

fn show_button(ui: &Ui, place: Rect, id: Id, icon: &str, name: &str, can_change: bool) -> Response {
    let is_enabled = can_change && ui.is_enabled();
    let sense = if is_enabled {
        // Sans le glissement, egui oublie un bouton appuyé plus de 0,8 s.
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let response = ui.interact(place, id, sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, name));
    let (visuals, painter) = (ui.visuals(), ui.painter());
    let around = place.shrink(INSET);
    let color = if !is_enabled {
        visuals.weak_text_color().gamma_multiply(DISABLED)
    } else if response.hovered() {
        let fill = visuals.widgets.hovered.weak_bg_fill;
        painter.rect_filled(around, BUTTON_RADIUS, fill);
        visuals.text_color()
    } else {
        visuals.weak_text_color()
    };
    let (center, font) = (Align2::CENTER_CENTER, FontId::proportional(ICON_SIZE));
    painter.text(place.center(), center, icon, font, color);
    if response.has_focus() {
        let edge = visuals.widgets.active.bg_stroke;
        painter.rect_stroke(around, BUTTON_RADIUS, edge, StrokeKind::Inside);
    }
    let response = response.on_hover_text(name);
    if is_enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}
