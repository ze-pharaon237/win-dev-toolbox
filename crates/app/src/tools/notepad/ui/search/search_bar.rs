//! « Chercher » dans la note affichée : la barre posée sur le coin de la note, et la recherche elle-même,
//! dans son propre thread (F-73, RG-360, RG-364, RG-426, RG-740).

use eframe::egui::{
    Area, Button, Context, Id, Key, Modifiers, Order, Popup, Rect, RichText, TextEdit, Ui,
    WidgetInfo, accesskit::Role, pos2,
};
use egui_phosphor::regular as icons;

use crate::ui::components::{
    input_bar,
    sides::{self, Side},
    top_bar,
};
use crate::{
    core::worker::Outcome,
    tools::notepad::{
        NotepadTool, View,
        domain::{
            editing::Editing,
            notes::note_index::NoteId,
            search::{Found, MOST, Query},
            text::note_text::Lines,
        },
        texts::Texts,
        ui::{formatting_bar::LEAST_BUTTON, note_editor::scroll_bar},
    },
};

/// Toute la barre (RG-699).
const WIDTH: f32 = 380.0;
const BUTTON_GAP: f32 = 4.0;
/// RG-740 : entre la barre et le bord de la note, et la place de la barre de défilement.
const MARGIN: f32 = 10.0;
const RIGHT_MARGIN: f32 = MARGIN + scroll_bar::WIDTH;
/// Ce qui reste du fond : le texte de la note se devine dessous.
const OPACITY: f32 = 0.7;

/// Ce que le thread doit chercher.
pub struct NoteSearch {
    pub id: NoteId,
    pub lines: Lines,
    pub query: Query,
}

/// Où aller dans les résultats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// RG-427 : le premier de la note.
    First,
    Next,
    Previous,
}

pub struct SearchBar {
    text: String,
    found: Vec<Found>,
    /// Le texte et la version de la note de la dernière demande.
    asked: Option<(String, u64)>,
    is_waiting: bool,
    /// Demandé avant l'arrivée des résultats.
    step: Option<Step>,
    takes_focus: bool,
}

impl SearchBar {
    fn new(text: String, step: Option<Step>) -> Self {
        Self {
            text,
            found: Vec::new(),
            asked: None,
            is_waiting: false,
            step,
            takes_focus: true,
        }
    }

    pub fn found(&self) -> &[Found] {
        &self.found
    }

    /// La note quitte l'écran : la recherche sera refaite à son retour.
    pub fn rest(&mut self) {
        *self = Self {
            takes_focus: false,
            ..Self::new(std::mem::take(&mut self.text), None)
        };
    }

    /// Le résultat sélectionné.
    fn current(&self, editing: &Editing) -> Option<usize> {
        let selection = editing.selection();
        let start = selection.start();
        let at = self.found.partition_point(|found| found.start() < start);
        let found = self.found.get(at)?;
        (found.start() == start && found.end() == selection.end()).then_some(at)
    }

    /// Le résultat demandé. Après le dernier, on revient au premier.
    fn target(&self, step: Step, editing: &Editing) -> Option<Found> {
        let count = self.found.len();
        let cursor = editing.selection().start();
        let at = match (step, self.current(editing)) {
            (Step::First, _) => 0,
            (Step::Next, Some(current)) => current + 1,
            (Step::Next, None) => self.found.partition_point(|found| found.start() < cursor),
            (Step::Previous, current) => {
                let before = self.found.partition_point(|found| found.start() < cursor);
                (current.unwrap_or(before) + count).checked_sub(1)?
            }
        };
        self.found.get(at.checked_rem(count)?).copied()
    }

    /// Rend l'étape demandée, et faux pour fermer.
    fn show(&mut self, ui: &mut Ui, texts: &Texts, editing: &Editing) -> (Option<Step>, bool) {
        let mut step = None;
        let mut is_open = true;
        // Avant le champ : il perdrait le clavier avec ces touches.
        if ui.is_enabled() && !Popup::is_any_open(ui.ctx()) {
            is_open = !ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        }
        ui.scope(|ui| {
            // La bordure reste visible sans le clavier : la barre est posée sur du texte.
            let visuals = ui.visuals_mut();
            visuals.extreme_bg_color = visuals.extreme_bg_color.gamma_multiply(OPACITY);
            visuals.widgets.inactive.bg_stroke = visuals.window_stroke;
            let id = ui.make_persistent_id("search_bar");
            if ui.memory(|memory| memory.has_focus(id)) {
                ui.input_mut(|input| {
                    // `Maj` d'abord : sans elle, `consume_key` accepte aussi les autres touches tenues.
                    if input.consume_key(Modifiers::SHIFT, Key::Enter) {
                        step = Some(Step::Previous);
                    } else if input.consume_key(Modifiers::NONE, Key::Enter) {
                        step = Some(Step::Next);
                    }
                });
            }
            input_bar::show(ui, f32::INFINITY, icons::MAGNIFYING_GLASS, |ui| {
                sides::show(ui, |ui, side| {
                    if side == Side::Left {
                        self.show_field(ui, id, texts);
                        return;
                    }
                    ui.spacing_mut().item_spacing.x = BUTTON_GAP;
                    let state = self.state(texts, editing);
                    if !state.is_empty() {
                        ui.label(RichText::new(state).weak().small());
                    }
                    top_bar::separator(ui);
                    let has_found = !self.found.is_empty();
                    for (icon, name, wanted) in [
                        (icons::ARROW_UP, &texts.previous_result, Step::Previous),
                        (icons::ARROW_DOWN, &texts.next_result, Step::Next),
                    ] {
                        if show_button(ui, icon, name, has_found) {
                            step = Some(wanted);
                        }
                    }
                    // RG-585 : à côté des flèches, pour ne pas traverser l'écran.
                    if show_button(ui, icons::X, &texts.close_search, true) {
                        is_open = false;
                    }
                });
            });
        });
        (step, is_open)
    }

    fn show_field(&mut self, ui: &mut Ui, id: Id, texts: &Texts) {
        let field = TextEdit::singleline(&mut self.text)
            .id(id)
            .hint_text(&texts.search)
            .desired_width(f32::INFINITY);
        let response = input_bar::field(ui, field);
        response.widget_info(|| WidgetInfo::labeled(Role::SearchInput, true, &texts.search));
        if std::mem::take(&mut self.takes_focus) {
            response.request_focus();
        }
    }

    fn state(&self, texts: &Texts, editing: &Editing) -> String {
        if self.text.is_empty() {
            return String::new();
        }
        if self.is_waiting && self.found.is_empty() {
            return texts.searching.clone();
        }
        let count = self.found.len();
        match self.current(editing) {
            Some(current) => texts.result_of(current + 1, count, count >= MOST),
            None => texts.results(count, count >= MOST),
        }
    }
}

/// RG-585 : de la taille des boutons de la barre du haut.
fn show_button(ui: &mut Ui, icon: &str, name: &str, is_enabled: bool) -> bool {
    let response = ui.add_enabled(is_enabled, Button::new(icon).min_size(LEAST_BUTTON));
    response.widget_info(|| WidgetInfo::labeled(Role::Button, is_enabled, name));
    response.on_hover_text(name).clicked()
}

impl NotepadTool {
    /// RG-426 : le texte sélectionné, s'il tient sur une ligne.
    pub(in crate::tools::notepad::ui) fn open_search(&mut self) {
        let Some(note) = &mut self.note else { return };
        let selected = note.shown_editing().selected_lines();
        let selected = match &selected[..] {
            [line] => line.text().to_owned(),
            _ => String::new(),
        };
        note.view.editor_mut(&mut note.editor).leave_focus();
        match &mut note.search {
            Some(search) => {
                if !selected.is_empty() {
                    search.text = selected;
                }
                search.takes_focus = true;
            }
            None => note.search = Some(SearchBar::new(selected, None)),
        }
    }

    /// RG-427 : dans la note que je viens d'ouvrir, au premier résultat.
    fn open_wanted_search(&mut self) {
        let Some(note) = &mut self.note else { return };
        let Some((_, text)) = self.searches.wanted.take_if(|(id, _)| *id == note.id) else {
            return;
        };
        // RG-468 : le source reste affiché, et c'est là qu'elle cherche.
        if !note.view.is_source() {
            note.view = View::Note;
        }
        note.view.editor_mut(&mut note.editor).leave_focus();
        note.search = Some(SearchBar::new(text, Some(Step::First)));
    }

    /// À chaque image : la réponse du thread, puis une nouvelle demande si le texte ou la note a changé.
    pub(in crate::tools::notepad) fn follow_search(&mut self, ctx: &Context) {
        self.open_wanted_search();
        let outcome = self.searches.in_note.poll();
        let Some(note) = &mut self.note else { return };
        let Some(search) = &mut note.search else {
            return;
        };
        if let Some((outcome, _)) = outcome {
            search.is_waiting = false;
            // Un plantage est déjà au journal (RG-44) : il n'y a alors aucun résultat.
            search.found = match outcome {
                Outcome::Done((id, found)) if id == note.id => found,
                _ => Vec::new(),
            };
        }
        let editing = note.view.editing_mut(&mut note.editing);
        let revision = editing.revision();
        let is_asked = search
            .asked
            .as_ref()
            .is_some_and(|(text, asked)| *text == search.text && *asked == revision);
        if !is_asked {
            search.asked = Some((search.text.clone(), revision));
            match Query::new(&search.text) {
                Some(query) => {
                    search.is_waiting = true;
                    let wanted = NoteSearch {
                        id: note.id,
                        lines: editing.text().lines().clone(),
                        query,
                    };
                    let ctx = ctx.clone();
                    self.searches
                        .in_note
                        .submit(wanted, move || ctx.request_repaint());
                }
                None => {
                    self.searches.in_note.cancel();
                    search.is_waiting = false;
                    search.found.clear();
                }
            }
        }
        if !search.is_waiting
            && let Some(step) = search.step.take()
            && let Some(found) = search.target(step, editing)
        {
            editing.go_to_found(found);
            note.view.editor_mut(&mut note.editor).reveal_cursor();
            ctx.request_repaint();
        }
    }

    /// RG-740 : dans le coin de la note, qui occupe `area`. Dans sa propre couche : la souris n'atteint pas
    /// le texte dessous.
    pub(in crate::tools::notepad::ui) fn show_search_bar(
        &mut self,
        ui: &Ui,
        texts: &Texts,
        area: Rect,
    ) {
        // Une fenêtre ouverte par-dessus reçoit `Échap` elle-même.
        let is_enabled = !self.has_dialog();
        let Some(note) = &mut self.note else { return };
        let editor = note.view.editor_mut(&mut note.editor);
        let Some(search) = &mut note.search else {
            editor.set_covered(0.0);
            return;
        };
        editor.set_covered(MARGIN + input_bar::HEIGHT);
        let width = WIDTH.min(area.width() - MARGIN - RIGHT_MARGIN);
        let corner = pos2(area.right() - RIGHT_MARGIN - width, area.top() + MARGIN);
        let bar = Area::new(Id::unique("note_search"))
            .order(Order::Middle)
            .fixed_pos(corner)
            .fade_in(false);
        let shown = bar.show(ui.ctx(), |ui| {
            ui.set_width(width);
            let editing = note.view.editing(&note.editing);
            ui.add_enabled_ui(is_enabled, |ui| search.show(ui, texts, editing))
                .inner
        });
        let (step, is_open) = shown.inner;
        if step.is_some() {
            search.step = step;
            ui.ctx().request_repaint();
        }
        if !is_open {
            self.searches.in_note.cancel();
            note.search = None;
            note.take_focus();
        }
    }
}
