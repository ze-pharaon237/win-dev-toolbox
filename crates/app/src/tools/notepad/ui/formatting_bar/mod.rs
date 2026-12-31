//! La barre au-dessus de la note : « Aujourd'hui », la mise en forme (RG-329, RG-332, RG-399, RG-400),
//! le lien, les accordéons, tâches, puces et blocs de code, puis le code source, la recherche, l'export et
//! l'aide.

use eframe::egui::{
    Align2, Button, CornerRadius, FontId, Popup, Response, RichText, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo, WidgetText, accesskit::Role, text::LayoutJob, vec2,
};
use egui_phosphor::regular as icons;

use super::{
    actions::{Action, DayAction, EditAction, FileAction, ViewAction},
    color_icons, formatted_text, help_bubble,
    shortcut_keys::ShortcutKeys,
};
use crate::{
    core::code_colors::CodeLanguage,
    tools::notepad::{
        domain::{
            markdown::source,
            notes::outside_file::FileFormat,
            settings::NotepadSettings,
            shortcuts::{HeldKey, Shortcut},
            text::{
                line_kind::LineKind,
                style::{Formatting, Highlight, Size, Style, TextColor},
            },
        },
        texts::Texts,
    },
    ui::theme,
};
use bar_menu::Item;

pub mod bar_menu;
pub mod day_picker;
pub mod language_menu;

/// RG-392 : la plus petite zone à cliquer.
pub const LEAST_BUTTON: Vec2 = vec2(28.0, 28.0);
/// RG-588 : la flèche d'un bouton avec un menu, dans le même cadre que lui.
const ARROW: Vec2 = vec2(21.0, 28.0);
const ARROW_ICON: f32 = 14.0;
/// Un peu plus de place à sa droite qu'à sa gauche.
const ARROW_SHIFT: f32 = 2.5;
/// RG-400
const CODE_LETTERS: &str = "`a`";
const SIZE_WIDTH: f32 = 84.0;
/// De chaque côté d'un trait.
pub const GROUP_SPACING: f32 = 7.0;
const SEPARATOR: f32 = 18.0;
/// Entre deux boutons d'un même groupe, et autour de leurs lettres.
const SPACING: f32 = 1.0;
const PADDING: Vec2 = vec2(6.0, 4.0);

/// Ce que la barre montre.
#[derive(Clone, Copy)]
pub struct Bar<'a> {
    pub texts: &'a Texts,
    pub settings: &'a NotepadSettings,
    pub keys: &'a ShortcutKeys,
    /// La mise en forme de l'endroit où est le curseur (RG-332), et le type de sa ligne.
    pub here: Style,
    pub kind: &'a LineKind,
    /// RG-342 : celui du bloc où est le curseur.
    pub language: Option<CodeLanguage>,
    /// RG-446 : un fichier modifié sur place. Ce qu'il ne peut pas garder est grisé.
    pub outside: Option<FileFormat>,
    /// RG-463 : le source est affiché. Ce qui met en forme est grisé.
    pub is_source: bool,
    /// Le menu dont le raccourci vient d'être pressé.
    pub asked: Option<Shortcut>,
    /// RG-573 : une note est affichée. Sinon, tout est grisé.
    pub is_active: bool,
    /// RG-416 : « Aujourd'hui » peut créer la première note.
    pub can_start: bool,
    /// RG-572
    pub is_tight: bool,
}

pub fn spacing(is_tight: bool) -> f32 {
    if is_tight { 0.0 } else { SPACING }
}

/// RG-592 : un trait fin entre deux groupes de boutons.
pub fn separator(ui: &mut Ui, is_tight: bool) {
    let around = if is_tight { 3.0 } else { GROUP_SPACING };
    let size = vec2(2.0 * around + 1.0, SEPARATOR);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let line = ui.visuals().window_stroke;
    ui.painter().vline(rect.center().x, rect.y_range(), line);
}

/// RG-592 : les boutons n'ont ni fond ni cadre, sauf sous la souris ou quand ils sont actifs.
pub fn use_flat_buttons(ui: &mut Ui) {
    let edge = hover_edge(ui);
    let widgets = &mut ui.visuals_mut().widgets;
    widgets.inactive.weak_bg_fill = theme::NO_FILL;
    widgets.inactive.bg_stroke = Stroke::NONE;
    for look in [&mut widgets.hovered, &mut widgets.active, &mut widgets.open] {
        look.bg_stroke = edge;
    }
}

/// La bordure d'un bouton sous la souris.
fn hover_edge(ui: &Ui) -> Stroke {
    Stroke::new(1.0, ui.visuals().weak_text_color().gamma_multiply(0.6))
}

pub fn padding(is_tight: bool) -> Vec2 {
    vec2(if is_tight { 4.0 } else { PADDING.x }, PADDING.y)
}

/// RG-571 : la partie du centre. Rend le bouton du lien, sous lequel s'ouvre sa bulle.
pub fn show_formatting(ui: &mut Ui, bar: Bar<'_>, actions: &mut Vec<Action>) -> Response {
    let texts = bar.texts;
    bar.show_sizes(ui, actions);
    for (shortcut, letters, name) in [
        (Shortcut::Bold, &*texts.bold_letter, &texts.bold),
        (Shortcut::Italic, &texts.italic_letter, &texts.italic),
        (
            Shortcut::Underline,
            &texts.underline_letter,
            &texts.underline,
        ),
        (Shortcut::Strike, &texts.strike_letter, &texts.strike),
        (Shortcut::Code, CODE_LETTERS, &texts.code),
    ] {
        let Some(formatting) = formatting(shortcut) else {
            continue;
        };
        let look = formatting.put(Style::default());
        let text = formatted(ui, letters, look);
        if bar.toggle(ui, text, name, formatting.is_in(bar.here), shortcut) {
            actions.push(Action::Edit(EditAction::Toggle(formatting)));
        }
    }
    let link = bar.show_link(ui, actions);
    separator(ui, bar.is_tight);
    bar.show_colors(ui, actions);
    bar.show_highlights(ui, actions);
    separator(ui, bar.is_tight);
    bar.show_line_kinds(ui, actions);
    link
}

/// RG-571 : la partie de droite, sans « Enregistrer » ni les tâches restantes.
pub fn show_other_buttons(ui: &mut Ui, bar: Bar<'_>, actions: &mut Vec<Action>) {
    ui.add_enabled_ui(bar.is_active, |ui| {
        bar.show_source(ui, actions);
        bar.show_search_and_export(ui, actions);
    });
    help_bubble::show(ui, bar.texts, bar.settings);
}

/// RG-340, RG-380. Rend le bouton sous lequel s'ouvre le calendrier.
pub fn show_days(ui: &mut Ui, bar: Bar<'_>, is_short: bool, actions: &mut Vec<Action>) -> Response {
    bar.show_days(ui, is_short, actions)
}

/// RG-340. Aussi affiché seul, quand il n'y a aucune note (RG-416).
pub fn show_today(
    ui: &mut Ui,
    texts: &Texts,
    keys: &ShortcutKeys,
    key: HeldKey,
    actions: &mut Vec<Action>,
) {
    let text = format!("{} {}", icons::CALENDAR_DOTS, texts.today);
    let button = main_button(ui, text, LEAST_BUTTON);
    let response = ui.add(button);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &texts.today));
    let shortcut = (key, Shortcut::Today);
    if keys.finish(ui, response, texts, &texts.today_help, shortcut) {
        actions.push(Action::Day(DayAction::Today));
    }
}

/// Un bouton à la couleur du thème.
fn main_button(ui: &Ui, text: String, least: Vec2) -> Button<'static> {
    let selection = ui.visuals().selection;
    let text = RichText::new(text).color(selection.stroke.color);
    Button::new(text).fill(selection.bg_fill).min_size(least)
}

/// La mise en forme d'un bouton qui se met et s'enlève.
pub fn formatting(shortcut: Shortcut) -> Option<Formatting> {
    Some(match shortcut {
        Shortcut::Bold => Formatting::Bold,
        Shortcut::Italic => Formatting::Italic,
        Shortcut::Underline => Formatting::Underline,
        Shortcut::Strike => Formatting::Strike,
        Shortcut::Code => Formatting::Code,
        _ => return None,
    })
}

pub fn formatted(ui: &Ui, text: &str, look: Style) -> LayoutJob {
    LayoutJob::single_section(text.to_owned(), formatted_text::format(ui.visuals(), look))
}

/// RG-446, RG-463 : ce bouton, ou son raccourci, a un sens dans ce qui est affiché.
pub fn allows(outside: Option<FileFormat>, is_source: bool, shortcut: Shortcut) -> bool {
    outside.is_none_or(|format| format.allows(shortcut)) && (!is_source || source::allows(shortcut))
}

/// L'aspect d'un bouton avec un menu.
#[derive(Clone, Copy)]
enum Joined {
    On,
    Off,
}

impl Bar<'_> {
    fn allows(&self, shortcut: Shortcut) -> bool {
        self.is_active && allows(self.outside, self.is_source, shortcut)
    }

    /// Rend vrai si on a cliqué.
    fn finish(&self, ui: &Ui, response: Response, name: &str, shortcut: Shortcut) -> bool {
        let shortcut = (self.settings.shortcut_key, shortcut);
        self.keys.finish(ui, response, self.texts, name, shortcut)
    }

    /// Des lettres qui montrent leur propre mise en forme. Un cadre dit qu'elle est active : une couleur
    /// de fond gênerait la lecture d'une lettre rouge.
    fn toggle(
        &self,
        ui: &mut Ui,
        text: LayoutJob,
        name: &str,
        is_on: bool,
        shortcut: Shortcut,
    ) -> bool {
        let mut button = Button::new(text).min_size(LEAST_BUTTON);
        if is_on {
            let visuals = ui.visuals();
            button = button.fill(visuals.faint_bg_color);
        }
        let is_enabled = self.allows(shortcut);
        let response = ui.add_enabled(is_enabled, button);
        if is_on {
            // Par-dessus : celle d'egui changerait la largeur du bouton.
            let visuals = ui.visuals();
            let edge = Stroke::new(1.5, visuals.selection.bg_fill);
            let radius = visuals.widgets.inactive.corner_radius;
            ui.painter()
                .rect_stroke(response.rect, radius, edge, StrokeKind::Inside);
        }
        response.widget_info(|| WidgetInfo::selected(Role::Button, is_enabled, is_on, name));
        self.finish(ui, response, name, shortcut)
    }

    /// Le bouton qui ouvre un menu, puis le menu. Rend l'élément choisi.
    fn menu(
        &self,
        ui: &mut Ui,
        button: Button<'_>,
        name: &str,
        help: &str,
        shortcut: Shortcut,
        items: Vec<Item<'_>>,
    ) -> Option<usize> {
        let response = ui.add_enabled(self.allows(shortcut), button);
        self.menu_under(ui, &response, name, help, shortcut, items)
    }

    fn menu_under(
        &self,
        ui: &Ui,
        response: &Response,
        name: &str,
        help: &str,
        shortcut: Shortcut,
        items: Vec<Item<'_>>,
    ) -> Option<usize> {
        let is_enabled = self.allows(shortcut);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, name));
        self.finish(ui, response.clone(), help, shortcut);
        bar_menu::show(ui, response, self.asked == Some(shortcut), items)
    }

    /// RG-588 : un seul bouton à l'écran, et deux zones : le dernier choix, puis la flèche du menu.
    fn joined(
        &self,
        ui: &mut Ui,
        text: impl Into<WidgetText>,
        look: Joined,
        shortcuts: [Shortcut; 2],
    ) -> [Response; 2] {
        let visuals = ui.visuals();
        let accent = visuals.selection.bg_fill;
        let lit = visuals.widgets.hovered.weak_bg_fill;
        let whole = visuals.widgets.inactive.corner_radius;
        let left = CornerRadius {
            ne: 0,
            se: 0,
            ..whole
        };
        let right = CornerRadius {
            nw: 0,
            sw: 0,
            ..whole
        };
        let caret = if self.allows(shortcuts[1]) {
            visuals.text_color()
        } else {
            visuals.weak_text_color().gamma_multiply(0.5)
        };
        let button = |text: WidgetText, radius: CornerRadius, least: Vec2| {
            Button::new(text).corner_radius(radius).min_size(least)
        };
        // La bordure est dessinée après, autour des deux zones. egui la compte dans la largeur d'un
        // bouton : une zone qui en aurait une seulement sous la souris changerait de largeur.
        let looks = visuals.widgets.clone();
        let faint = visuals.faint_bg_color;
        let widgets = &mut ui.visuals_mut().widgets;
        for look in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.active,
            &mut widgets.open,
        ] {
            look.bg_stroke = Stroke::NONE;
        }
        if matches!(look, Joined::On) {
            widgets.inactive.weak_bg_fill = faint;
        }
        // Rempli après : le fond de la flèche, tant que son menu est ouvert.
        let behind = ui.painter().add(Shape::Noop);
        let is_first_enabled =
            self.allows(shortcuts[0]) || (self.can_start && shortcuts[0] == Shortcut::Today);
        let (gap, padding) = (ui.spacing().item_spacing.x, ui.spacing().button_padding.x);
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.spacing_mut().button_padding.x = padding.min(5.0);
        let main = button(text.into(), left, vec2(24.0, LEAST_BUTTON.y));
        let main = ui.add_enabled(is_first_enabled, main);
        ui.spacing_mut().item_spacing.x = gap;
        ui.spacing_mut().button_padding.x = 2.0;
        let arrow = button(WidgetText::default(), right, ARROW);
        let arrow = ui.add_enabled(self.allows(shortcuts[1]), arrow);
        ui.spacing_mut().button_padding.x = padding;
        ui.visuals_mut().widgets = looks;
        // RG-588 : une seule bordure pour les deux zones, et seule celle sous la souris est éclairée.
        let both = main.rect.union(arrow.rect);
        let is_open = Popup::menu(&arrow).is_open();
        if is_open {
            ui.painter()
                .set(behind, Shape::rect_filled(arrow.rect, right, lit));
        }
        let edge = match look {
            Joined::On => Stroke::new(1.5, accent),
            Joined::Off if is_open || main.hovered() || arrow.hovered() => hover_edge(ui),
            Joined::Off => Stroke::NONE,
        };
        let font = FontId::proportional(ARROW_ICON);
        let at = arrow.rect.center() - vec2(ARROW_SHIFT, 0.0);
        ui.painter()
            .text(at, Align2::CENTER_CENTER, icons::CARET_DOWN, font, caret);
        ui.painter()
            .rect_stroke(both, whole, edge, StrokeKind::Inside);
        [main, arrow]
    }

    /// Le bouton qui refait le dernier choix, et sa flèche. Rend vrai s'il est cliqué.
    fn toggle_with_arrow(
        &self,
        ui: &mut Ui,
        text: LayoutJob,
        name: &str,
        is_on: bool,
        shortcuts: [Shortcut; 2],
    ) -> (bool, Response) {
        let look = if is_on { Joined::On } else { Joined::Off };
        let [main, arrow] = self.joined(ui, text, look, shortcuts);
        let is_enabled = self.allows(shortcuts[0]);
        main.widget_info(|| WidgetInfo::selected(Role::Button, is_enabled, is_on, name));
        (self.finish(ui, main, name, shortcuts[0]), arrow)
    }

    // --- « Aujourd'hui » (RG-340, RG-380) ---

    fn show_days(&self, ui: &mut Ui, is_short: bool, actions: &mut Vec<Action>) -> Response {
        let texts = self.texts;
        let text = if is_short {
            color_icons::TODAY.to_owned()
        } else {
            format!("{} {}", color_icons::TODAY, texts.today)
        };
        let shortcuts = [Shortcut::Today, Shortcut::DayMenu];
        let [main, arrow] = self.joined(ui, text, Joined::Off, shortcuts);
        let is_enabled = main.enabled();
        main.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, &texts.today));
        if self.finish(ui, main, &texts.today_help, Shortcut::Today) {
            actions.push(Action::Day(DayAction::Today));
        }
        let items = [&texts.yesterday, &texts.tomorrow, &texts.pick_day].map(|name| Item {
            name,
            text: formatted(ui, name, Style::default()),
            is_current: false,
        });
        let name = &texts.other_day;
        let chosen = self.menu_under(ui, &arrow, name, name, Shortcut::DayMenu, items.into());
        actions.extend(chosen.map(|chosen| match chosen {
            0 => Action::Day(DayAction::Yesterday),
            1 => Action::Day(DayAction::Tomorrow),
            _ => Action::Day(DayAction::Pick),
        }));
        arrow
    }

    // --- Taille, couleur et surlignage ---

    /// RG-517
    fn show_sizes(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let texts = self.texts;
        let current = texts.size_name(self.here.size);
        let button = Button::new(format!("{current} {}", icons::CARET_DOWN))
            .min_size(vec2(SIZE_WIDTH, LEAST_BUTTON.y));
        let items =
            Size::ALL.map(|size| self.item(ui, texts.size_name(size), Formatting::Size(size)));
        let name = format!("{} : {current}", texts.size);
        let shortcut = Shortcut::SizeMenu;
        let chosen = self.menu(ui, button, &name, &texts.size, shortcut, items.into());
        actions.extend(
            chosen.map(|chosen| Action::Edit(EditAction::Put(Formatting::Size(Size::ALL[chosen])))),
        );
    }

    /// RG-387, RG-388 : le bouton refait le dernier choix, la flèche ouvre le menu.
    fn show_colors(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let texts = self.texts;
        let last = self.settings.last_color;
        let look = Formatting::Color(Some(last));
        let name = format!("{} : {}", texts.color, texts.color_name(last));
        let text = formatted(ui, "A", look.put(Style::default()));
        let shortcuts = [Shortcut::Color, Shortcut::ColorMenu];
        let is_on = look.is_in(self.here);
        let (is_clicked, arrow) = self.toggle_with_arrow(ui, text, &name, is_on, shortcuts);
        if is_clicked {
            actions.push(Action::Edit(EditAction::Toggle(look)));
        }
        let mut items = vec![self.item(ui, &texts.no_color, Formatting::Color(None))];
        items.extend(TextColor::ALL.map(|color| {
            let look = Formatting::Color(Some(color));
            self.item(ui, texts.color_name(color), look)
        }));
        let name = &texts.choose_color;
        let chosen = self.menu_under(ui, &arrow, name, name, Shortcut::ColorMenu, items);
        actions.extend(chosen.map(|chosen| match chosen.checked_sub(1) {
            None => Action::Edit(EditAction::Put(Formatting::Color(None))),
            Some(chosen) => Action::Edit(EditAction::ChooseColor(TextColor::ALL[chosen])),
        }));
    }

    fn show_highlights(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let texts = self.texts;
        let last = self.settings.last_highlight;
        let look = Formatting::Highlight(Some(last));
        let name = format!("{} : {}", texts.highlight, texts.highlight_name(last));
        let text = formatted(ui, "ab", look.put(Style::default()));
        let shortcuts = [Shortcut::Highlight, Shortcut::HighlightMenu];
        let is_on = look.is_in(self.here);
        let (is_clicked, arrow) = self.toggle_with_arrow(ui, text, &name, is_on, shortcuts);
        if is_clicked {
            actions.push(Action::Edit(EditAction::Toggle(look)));
        }
        let mut items = vec![self.item(ui, &texts.common().none, Formatting::Highlight(None))];
        items.extend(Highlight::ALL.map(|highlight| {
            let look = Formatting::Highlight(Some(highlight));
            self.item(ui, texts.highlight_name(highlight), look)
        }));
        let name = &texts.choose_highlight;
        let chosen = self.menu_under(ui, &arrow, name, name, Shortcut::HighlightMenu, items);
        actions.extend(chosen.map(|chosen| match chosen.checked_sub(1) {
            None => Action::Edit(EditAction::Put(Formatting::Highlight(None))),
            Some(chosen) => Action::Edit(EditAction::ChooseHighlight(Highlight::ALL[chosen])),
        }));
    }

    /// Une ligne de menu, dans sa propre mise en forme. Une coche dit que c'est le choix actuel.
    fn item<'a>(&self, ui: &Ui, name: &'a str, formatting: Formatting) -> Item<'a> {
        let is_current = formatting.is_in(self.here);
        let mark = if is_current { icons::CHECK } else { " " };
        let mut text = formatted(ui, name, formatting.put(Style::default()));
        let plain = formatted_text::format(ui.visuals(), Style::default());
        text.append(&format!("  {mark}"), 0.0, plain);
        Item {
            name,
            text,
            is_current,
        }
    }

    // --- Accordéon, tâche, puce et bloc de code (RG-382, RG-409) ---

    fn show_line_kinds(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let texts = self.texts;
        let kind = self.kind;
        let is_task = matches!(kind, LineKind::Task { .. });
        for (shortcut, icon, name, is_on, action) in [
            (
                Shortcut::Accordion,
                icons::CARET_CIRCLE_DOWN,
                &texts.accordion,
                false,
                Action::Edit(EditAction::AddAccordion),
            ),
            (
                Shortcut::Task,
                icons::CHECK_SQUARE,
                &texts.task,
                is_task,
                Action::Edit(EditAction::ToggleKind(LineKind::TASK)),
            ),
            (
                Shortcut::Bullet,
                icons::LIST_BULLETS,
                &texts.bullet,
                *kind == LineKind::Bullet,
                Action::Edit(EditAction::ToggleKind(LineKind::Bullet)),
            ),
            (
                Shortcut::Quote,
                icons::QUOTES,
                &texts.quote,
                *kind == LineKind::Quote,
                Action::Edit(EditAction::ToggleKind(LineKind::Quote)),
            ),
        ] {
            let text = formatted(ui, icon, Style::default());
            if self.toggle(ui, text, name, is_on, shortcut) {
                actions.push(action);
            }
        }
        let text = formatted(ui, icons::BRACKETS_CURLY, Style::default());
        let shortcuts = [Shortcut::CodeBlock, Shortcut::CodeMenu];
        let name = &texts.code_block;
        let (is_clicked, arrow) = self.toggle_with_arrow(ui, text, name, kind.is_code(), shortcuts);
        if is_clicked {
            actions.push(Action::Edit(EditAction::ToggleCodeBlock));
        }
        self.show_languages(ui, &arrow, actions);
    }

    /// RG-387, RG-425
    fn show_languages(&self, ui: &Ui, arrow: &Response, actions: &mut Vec<Action>) {
        let texts = self.texts;
        let name = &texts.choose_language;
        let is_enabled = self.allows(Shortcut::CodeMenu);
        arrow.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, name));
        self.finish(ui, arrow.clone(), name, Shortcut::CodeMenu);
        let is_asked = self.asked == Some(Shortcut::CodeMenu);
        let chosen = language_menu::show(ui, arrow, is_asked, texts, self.language);
        actions.extend(chosen.map(|language| Action::Edit(EditAction::ChooseLanguage(language))));
    }

    // --- Lien, code source, recherche et export ---

    /// RG-422 : grisé dans un bloc de code.
    fn show_link(&self, ui: &mut Ui, actions: &mut Vec<Action>) -> Response {
        let name = &self.texts.link;
        let is_enabled = !self.kind.is_code() && self.allows(Shortcut::Link);
        let button = Button::new(color_icons::LINK).min_size(LEAST_BUTTON);
        let response = ui.add_enabled(is_enabled, button);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, name));
        if self.finish(ui, response.clone(), name, Shortcut::Link) {
            actions.push(Action::OpenLink);
        }
        response
    }

    /// RG-462 : un `.txt` n'a pas de mise en forme, ni donc de source.
    fn has_source(&self) -> bool {
        self.outside != Some(FileFormat::Text)
    }

    /// RG-462 : son icône et son nom disent où mène le clic. Il n'a pas de raccourci.
    fn show_source(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        if !self.has_source() {
            return;
        }
        let (icon, name) = if self.is_source {
            (icons::TEXT_AA, &self.texts.leave_source)
        } else {
            (icons::CODE, &self.texts.show_source)
        };
        let response = ui.add(Button::new(icon).min_size(LEAST_BUTTON));
        let is_enabled = response.enabled();
        response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, name));
        if response.on_hover_text(name).clicked() {
            actions.push(Action::View(ViewAction::ToggleSource));
        }
    }

    fn show_search_and_export(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let texts = self.texts;
        for (shortcut, icon, name, action) in [
            (
                Shortcut::Search,
                icons::MAGNIFYING_GLASS,
                &texts.search,
                Action::Search,
            ),
            (
                Shortcut::Export,
                icons::EXPORT,
                &texts.export,
                Action::File(FileAction::Export),
            ),
        ] {
            let response = ui.add(Button::new(icon).min_size(LEAST_BUTTON));
            let is_enabled = response.enabled();
            response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, name));
            if self.finish(ui, response, name, shortcut) {
                actions.push(action);
            }
        }
    }
}
