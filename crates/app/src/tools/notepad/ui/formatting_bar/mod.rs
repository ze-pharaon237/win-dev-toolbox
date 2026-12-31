//! La barre au-dessus de la note : « Aujourd'hui », la mise en forme (RG-329, RG-332, RG-399, RG-400),
//! le lien, les accordéons, tâches, puces et blocs de code, puis le code source, la recherche, l'export et
//! l'aide.

use eframe::egui::{
    Button, Response, RichText, Stroke, Ui, Vec2, WidgetInfo, accesskit::Role, text::LayoutJob,
    vec2,
};
use egui_phosphor::regular as icons;

use super::{
    actions::{Action, DayAction, EditAction, FileAction, ViewAction},
    formatted_text, help_bubble,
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
};
use bar_menu::Item;

pub mod bar_menu;
pub mod day_picker;
pub mod language_menu;

/// RG-392 : la plus petite zone à cliquer.
pub const LEAST_BUTTON: Vec2 = vec2(28.0, 28.0);
pub const LEAST_ARROW: Vec2 = vec2(24.0, 28.0);
/// RG-400
const CODE_LETTERS: &str = "`a`";
const SIZE_WIDTH: f32 = 84.0;
const GROUP_SPACING: f32 = 8.0;
/// Entre deux boutons d'un même groupe, et autour de leurs lettres.
const SPACING: f32 = 3.0;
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
}

/// Les boutons sous lesquels s'ouvre une bulle : le calendrier et le lien.
pub struct Anchors {
    pub day_menu: Response,
    pub link: Response,
}

pub fn show(ui: &mut Ui, bar: Bar<'_>, actions: &mut Vec<Action>) -> Anchors {
    let texts = bar.texts;
    // RG-421 : sur deux lignes si le panneau et la fenêtre ne laissent pas assez de place.
    let anchors = ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(SPACING);
        ui.spacing_mut().button_padding = PADDING;
        let day_menu = bar.show_days(ui, actions);
        ui.add_space(GROUP_SPACING);
        bar.show_sizes(ui, actions);
        ui.add_space(GROUP_SPACING);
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
        ui.add_space(GROUP_SPACING);
        bar.show_colors(ui, actions);
        ui.add_space(SPACING);
        bar.show_highlights(ui, actions);
        ui.add_space(GROUP_SPACING);
        bar.show_line_kinds(ui, actions);
        // Tout à droite de leur ligne, et toujours ensemble : la bulle d'aide s'aligne sur ce bord.
        let count = if bar.has_source() { 4.0 } else { 3.0 };
        let buttons = count * LEAST_BUTTON.x + (count - 1.0) * SPACING;
        if ui.available_size_before_wrap().x < buttons {
            ui.end_row();
        }
        let room = ui.available_size_before_wrap().x - buttons;
        if room > 0.0 {
            ui.add_space(room);
        }
        bar.show_source(ui, actions);
        bar.show_search_and_export(ui, actions);
        help_bubble::show(ui, texts, bar.settings);
        Anchors { day_menu, link }
    });
    anchors.inner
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

impl Bar<'_> {
    fn allows(&self, shortcut: Shortcut) -> bool {
        allows(self.outside, self.is_source, shortcut)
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
            let edge = Stroke::new(1.5, visuals.selection.bg_fill);
            button = button.fill(visuals.faint_bg_color).stroke(edge);
        }
        let is_enabled = self.allows(shortcut);
        let response = ui.add_enabled(is_enabled, button);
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
    ) -> (Response, Option<usize>) {
        let is_enabled = self.allows(shortcut);
        let response = ui.add_enabled(is_enabled, button);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, name));
        self.finish(ui, response.clone(), help, shortcut);
        let is_asked = self.asked == Some(shortcut);
        let chosen = bar_menu::show(ui, &response, is_asked, items);
        (response, chosen)
    }

    // --- « Aujourd'hui » (RG-340, RG-380) ---

    fn show_days(&self, ui: &mut Ui, actions: &mut Vec<Action>) -> Response {
        let texts = self.texts;
        ui.add_enabled_ui(self.allows(Shortcut::Today), |ui| {
            show_today(ui, texts, self.keys, self.settings.shortcut_key, actions);
        });
        let arrow = main_button(ui, icons::CARET_DOWN.to_owned(), LEAST_ARROW);
        let items = [&texts.yesterday, &texts.tomorrow, &texts.pick_day].map(|name| Item {
            name,
            text: formatted(ui, name, Style::default()),
            is_current: false,
        });
        let name = &texts.other_day;
        let (response, chosen) = self.menu(ui, arrow, name, name, Shortcut::DayMenu, items.into());
        actions.extend(chosen.map(|chosen| match chosen {
            0 => Action::Day(DayAction::Yesterday),
            1 => Action::Day(DayAction::Tomorrow),
            _ => Action::Day(DayAction::Pick),
        }));
        response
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
        let (_, chosen) = self.menu(ui, button, &name, &texts.size, shortcut, items.into());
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
        if self.toggle(ui, text, &name, look.is_in(self.here), Shortcut::Color) {
            actions.push(Action::Edit(EditAction::Toggle(look)));
        }
        let mut items = vec![self.item(ui, &texts.no_color, Formatting::Color(None))];
        items.extend(TextColor::ALL.map(|color| {
            let look = Formatting::Color(Some(color));
            self.item(ui, texts.color_name(color), look)
        }));
        let name = &texts.choose_color;
        let arrow = Button::new(icons::CARET_DOWN).min_size(LEAST_ARROW);
        let (_, chosen) = self.menu(ui, arrow, name, name, Shortcut::ColorMenu, items);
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
        if self.toggle(ui, text, &name, look.is_in(self.here), Shortcut::Highlight) {
            actions.push(Action::Edit(EditAction::Toggle(look)));
        }
        let mut items = vec![self.item(ui, &texts.common().none, Formatting::Highlight(None))];
        items.extend(Highlight::ALL.map(|highlight| {
            let look = Formatting::Highlight(Some(highlight));
            self.item(ui, texts.highlight_name(highlight), look)
        }));
        let name = &texts.choose_highlight;
        let arrow = Button::new(icons::CARET_DOWN).min_size(LEAST_ARROW);
        let (_, chosen) = self.menu(ui, arrow, name, name, Shortcut::HighlightMenu, items);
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
            (
                Shortcut::CodeBlock,
                icons::BRACKETS_CURLY,
                &texts.code_block,
                kind.is_code(),
                Action::Edit(EditAction::ToggleCodeBlock),
            ),
        ] {
            let text = formatted(ui, icon, Style::default());
            if self.toggle(ui, text, name, is_on, shortcut) {
                actions.push(action);
            }
        }
        self.show_languages(ui, actions);
    }

    /// RG-387, RG-425
    fn show_languages(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let texts = self.texts;
        let name = &texts.choose_language;
        let is_enabled = self.allows(Shortcut::CodeMenu);
        let arrow = Button::new(icons::CARET_DOWN).min_size(LEAST_ARROW);
        let arrow = ui.add_enabled(is_enabled, arrow);
        arrow.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, name));
        self.finish(ui, arrow.clone(), name, Shortcut::CodeMenu);
        let is_asked = self.asked == Some(Shortcut::CodeMenu);
        let chosen = language_menu::show(ui, &arrow, is_asked, texts, self.language);
        actions.extend(chosen.map(|language| Action::Edit(EditAction::ChooseLanguage(language))));
    }

    // --- Lien, code source, recherche et export ---

    /// RG-422 : grisé dans un bloc de code.
    fn show_link(&self, ui: &mut Ui, actions: &mut Vec<Action>) -> Response {
        let name = &self.texts.link;
        let is_enabled = !self.kind.is_code() && self.allows(Shortcut::Link);
        let button = Button::new(icons::LINK).min_size(LEAST_BUTTON);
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
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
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
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
            if self.finish(ui, response, name, shortcut) {
                actions.push(action);
            }
        }
    }
}
