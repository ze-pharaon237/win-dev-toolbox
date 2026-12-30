//! La barre au-dessus de la note : « Aujourd'hui », la mise en forme (RG-329, RG-332, RG-399, RG-400),
//! les accordéons, tâches, puces et blocs de code, puis les tâches restantes et l'aide.

use eframe::egui::{
    Align, Button, Layout, Response, RichText, Stroke, Ui, Vec2, WidgetInfo, accesskit::Role,
    text::LayoutJob, vec2,
};
use egui_phosphor::regular as icons;

use super::{
    actions::Action,
    bar_menu::{self, Item},
    formatted_text, help_bubble,
    shortcut_keys::ShortcutKeys,
};
use crate::tools::notepad::{
    domain::{
        line_kind::LineKind,
        settings::NotepadSettings,
        shortcuts::Shortcut,
        style::{Formatting, Highlight, Size, Style, TextColor},
    },
    texts::Texts,
};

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
    /// RG-373
    pub tasks_left: usize,
    /// Le menu dont le raccourci vient d'être pressé.
    pub asked: Option<Shortcut>,
}

/// Rend la flèche d'« Aujourd'hui » : le calendrier s'ouvre dessous.
pub fn show(ui: &mut Ui, bar: Bar<'_>, actions: &mut Vec<Action>) -> Response {
    let texts = bar.texts;
    let arrow = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = SPACING;
        ui.spacing_mut().button_padding = PADDING;
        let arrow = bar.show_days(ui, actions);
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
                actions.push(Action::Toggle(formatting));
            }
        }
        ui.add_space(GROUP_SPACING);
        bar.show_colors(ui, actions);
        ui.add_space(SPACING);
        bar.show_highlights(ui, actions);
        ui.add_space(GROUP_SPACING);
        bar.show_line_kinds(ui, actions);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            help_bubble::show(ui, texts, bar.settings);
            // RG-373
            let count = texts.to_do(bar.tasks_left);
            let text = format!("{} {count}", icons::CHECK_SQUARE);
            let button = Button::new(text).min_size(LEAST_BUTTON);
            let response = ui.add(button);
            response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &count));
            if bar.finish(ui, response, &texts.tasks_left, Shortcut::TasksLeft) {
                actions.push(Action::ShowTasks);
            }
        });
        arrow
    });
    arrow.inner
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

impl Bar<'_> {
    /// RG-370, RG-371 : l'info-bulle avec le raccourci, et sa lettre. Rend vrai si on a cliqué.
    fn finish(&self, ui: &Ui, response: Response, name: &str, shortcut: Shortcut) -> bool {
        self.keys.paint(ui, response.rect, shortcut);
        let key = self.settings.shortcut_key;
        let help = self.texts.with_shortcut(name, key, shortcut);
        response.on_hover_text(help).clicked()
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
        let response = ui.add(button);
        response.widget_info(|| WidgetInfo::selected(Role::Button, true, is_on, name));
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
        let response = ui.add(button);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
        self.finish(ui, response.clone(), help, shortcut);
        let is_asked = self.asked == Some(shortcut);
        let chosen = bar_menu::show(ui, &response, is_asked, items);
        (response, chosen)
    }

    // --- « Aujourd'hui » (RG-340, RG-380) ---

    fn show_days(&self, ui: &mut Ui, actions: &mut Vec<Action>) -> Response {
        let texts = self.texts;
        let selection = ui.visuals().selection;
        let (fill, color) = (selection.bg_fill, selection.stroke.color);
        let look = |text: String, least: Vec2| {
            let text = RichText::new(text).color(color);
            Button::new(text).fill(fill).min_size(least)
        };
        let text = format!("{} {}", icons::CALENDAR_DOTS, texts.today);
        let response = ui.add(look(text, LEAST_BUTTON));
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &texts.today));
        if self.finish(ui, response, &texts.today_help, Shortcut::Today) {
            actions.push(Action::OpenToday);
        }
        let arrow = look(icons::CARET_DOWN.to_owned(), LEAST_ARROW);
        let items = [&texts.yesterday, &texts.tomorrow, &texts.pick_day].map(|name| Item {
            name,
            text: formatted(ui, name, Style::default()),
            is_current: false,
        });
        let name = &texts.other_day;
        let (response, chosen) = self.menu(ui, arrow, name, name, Shortcut::DayMenu, items.into());
        actions.extend(chosen.map(|chosen| match chosen {
            0 => Action::OpenYesterday,
            1 => Action::OpenTomorrow,
            _ => Action::PickDay,
        }));
        response
    }

    // --- Taille, couleur et surlignage ---

    /// RG-331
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
        actions.extend(chosen.map(|chosen| Action::Put(Formatting::Size(Size::ALL[chosen]))));
    }

    /// RG-387, RG-388 : le bouton refait le dernier choix, la flèche ouvre le menu.
    fn show_colors(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let texts = self.texts;
        let last = self.settings.last_color;
        let look = Formatting::Color(Some(last));
        let name = format!("{} : {}", texts.color, texts.color_name(last));
        let text = formatted(ui, "A", look.put(Style::default()));
        if self.toggle(ui, text, &name, look.is_in(self.here), Shortcut::Color) {
            actions.push(Action::Toggle(look));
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
            None => Action::Put(Formatting::Color(None)),
            Some(chosen) => Action::ChooseColor(TextColor::ALL[chosen]),
        }));
    }

    fn show_highlights(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let texts = self.texts;
        let last = self.settings.last_highlight;
        let look = Formatting::Highlight(Some(last));
        let name = format!("{} : {}", texts.highlight, texts.highlight_name(last));
        let text = formatted(ui, "ab", look.put(Style::default()));
        if self.toggle(ui, text, &name, look.is_in(self.here), Shortcut::Highlight) {
            actions.push(Action::Toggle(look));
        }
        let mut items = vec![self.item(ui, &texts.no_highlight, Formatting::Highlight(None))];
        items.extend(Highlight::ALL.map(|highlight| {
            let look = Formatting::Highlight(Some(highlight));
            self.item(ui, texts.highlight_name(highlight), look)
        }));
        let name = &texts.choose_highlight;
        let arrow = Button::new(icons::CARET_DOWN).min_size(LEAST_ARROW);
        let (_, chosen) = self.menu(ui, arrow, name, name, Shortcut::HighlightMenu, items);
        actions.extend(chosen.map(|chosen| match chosen.checked_sub(1) {
            None => Action::Put(Formatting::Highlight(None)),
            Some(chosen) => Action::ChooseHighlight(Highlight::ALL[chosen]),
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
                Action::AddAccordion,
            ),
            (
                Shortcut::Task,
                icons::CHECK_SQUARE,
                &texts.task,
                is_task,
                Action::ToggleKind(LineKind::TASK),
            ),
            (
                Shortcut::Bullet,
                icons::LIST_BULLETS,
                &texts.bullet,
                *kind == LineKind::Bullet,
                Action::ToggleKind(LineKind::Bullet),
            ),
            (
                Shortcut::CodeBlock,
                icons::BRACKETS_CURLY,
                &texts.code_block,
                kind.is_code(),
                Action::ToggleCodeBlock,
            ),
        ] {
            let text = formatted(ui, icon, Style::default());
            if self.toggle(ui, text, name, is_on, shortcut) {
                actions.push(action);
            }
        }
    }
}
