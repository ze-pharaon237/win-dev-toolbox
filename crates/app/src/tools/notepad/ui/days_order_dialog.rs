//! « Ranger les jours » : dans quel ordre, quelle partie de la note, et ce que cela changera (F-104, RG-784
//! à RG-791).

use eframe::egui::{ScrollArea, TextStyle, Ui};
use egui_phosphor::regular as icons;

use crate::{
    tools::notepad::{
        NotepadTool, OpenNote,
        domain::{
            editing::{
                Editing,
                days_order::{DaysOrder, DaysPart, DaysPlan, LEAST_DAYS},
            },
            notes::note_index::NoteId,
            text::{line_kind::LineKind, outline},
        },
        texts::Texts,
    },
    ui::components::{
        buttons::radio_button,
        dialogs::dialog,
        list_row::{self, ListRow},
    },
};

const WIDTH: f32 = 440.0;
const LINE_GAP: f32 = 2.0;
/// RG-791 : au-delà, la liste défile.
const ROWS: f32 = 3.5;
/// Du début d'un long texte. La rangée le coupe encore à sa largeur.
const LONGEST: usize = 100;

/// Ce que je choisis avant de ranger.
pub struct DaysQuestion {
    id: NoteId,
    order: DaysOrder,
    part: DaysPart,
    /// RG-786 : le nombre de jours de chaque partie, dans l'ordre de `DaysPart::ALL`.
    counts: [usize; 4],
    has_selection: bool,
    plan: DaysPlan,
    /// Ce qui a servi à calculer `plan`.
    seen: Option<(u64, DaysOrder, DaysPart)>,
}

/// Ma réponse.
#[derive(Clone, Copy)]
enum End {
    Sort,
    Cancel,
}

impl DaysQuestion {
    fn new(note: &OpenNote, order: DaysOrder) -> Self {
        let editing = &note.editing;
        Self {
            id: note.id,
            order,
            part: DaysPart::default(),
            counts: DaysPart::ALL.map(|part| editing.days_plan(part, order).count()),
            has_selection: !editing.selection().is_empty(),
            plan: DaysPlan::default(),
            seen: None,
        }
    }

    /// RG-787 : calculé seulement quand un choix change.
    fn follow(&mut self, editing: &Editing) {
        let seen = Some((editing.revision(), self.order, self.part));
        if self.seen != seen {
            self.seen = seen;
            self.plan = editing.days_plan(self.part, self.order);
        }
    }

    fn show_choices(&mut self, ui: &mut Ui, texts: &Texts) {
        ui.add_space(8.0);
        ui.strong(&texts.days_order);
        for order in DaysOrder::ALL {
            let name = match order {
                DaysOrder::OldestFirst => &texts.oldest_first,
                DaysOrder::NewestFirst => &texts.newest_first,
            };
            radio_button::value(ui, &mut self.order, order, name);
        }
        ui.add_space(8.0);
        ui.strong(&texts.days_part);
        for (part, count) in DaysPart::ALL.into_iter().zip(self.counts) {
            let name = match part {
                DaysPart::Whole => &texts.whole_note,
                DaysPart::AboveCursor => &texts.above_cursor,
                DaysPart::BelowCursor => &texts.below_cursor,
                DaysPart::Selection if !self.has_selection => continue,
                DaysPart::Selection => &texts.selection,
            };
            ui.add_enabled_ui(count >= LEAST_DAYS, |ui| {
                radio_button::value(ui, &mut self.part, part, name);
            });
        }
        ui.add_space(8.0);
    }

    fn show_plan(&self, ui: &mut Ui, texts: &Texts) {
        let plan = &self.plan;
        if let Some((first, last)) = plan.dates() {
            ui.label(texts.dated_accordions(plan.count(), first, last));
        }
        match plan.moved() {
            0 => ui.label(&texts.days_in_order),
            moved => ui.label(texts.days_move(moved)),
        };
        if plan.nested > 0 {
            ui.label(texts.nested_days(plan.nested));
        }
    }

    /// RG-791 : rend la ligne de l'élément choisi.
    fn show_between(&self, ui: &mut Ui, texts: &Texts, editing: &Editing) -> Option<usize> {
        let between = &self.plan.between;
        if between.is_empty() {
            return None;
        }
        ui.add_space(8.0);
        ui.label(texts.between(between.len()));
        ui.spacing_mut().item_spacing.y = 0.0;
        let height = ui.text_style_height(&TextStyle::Body) + 2.0 * list_row::PADDING.y;
        let mut chosen = None;
        // Seules les rangées visibles sont dessinées.
        let list = ScrollArea::vertical().max_height(ROWS * height);
        list.show_rows(ui, height, between.len(), |ui, range| {
            for line in &between[range] {
                let (icon, text) = shown(editing, *line, texts);
                let row = ListRow {
                    name: &texts.line_and_text(*line, &text),
                    details: "",
                    is_current: false,
                    is_pinned: false,
                    icon: Some(icon),
                };
                if row.show(ui).clicked() {
                    chosen = Some(*line);
                }
            }
        });
        chosen
    }
}

/// L'icône de cet élément, et le début de son texte.
fn shown(editing: &Editing, line: usize, texts: &Texts) -> (&'static str, String) {
    let lines = editing.text().lines();
    let first = &lines[line];
    let (icon, text) = match first.kind() {
        LineKind::Text => (icons::TEXT_ALIGN_LEFT, first.text()),
        LineKind::Accordion(_) if first.text().is_empty() => {
            (icons::CARET_RIGHT, &*texts.empty_title)
        }
        LineKind::Accordion(_) => (icons::CARET_RIGHT, first.text()),
        LineKind::Task { is_done: true } => (icons::CHECK_SQUARE, first.text()),
        LineKind::Task { is_done: false } => (icons::SQUARE, first.text()),
        LineKind::Bullet => (icons::LIST_BULLETS, first.text()),
        LineKind::Quote => (icons::QUOTES, first.text()),
        LineKind::Code(_) => {
            // La première ligne écrite du bloc.
            let mut block = lines[outline::block(lines, line)].iter();
            let written = block.find(|line| !line.text().trim().is_empty());
            (icons::CODE, written.map_or("", |line| line.text()))
        }
    };
    (icon, text.trim().chars().take(LONGEST).collect())
}

impl NotepadTool {
    pub(super) fn ask_to_sort_days(&mut self) {
        let Some(note) = &self.note else { return };
        let order = self.settings.days_order;
        self.days_question = Some(DaysQuestion::new(note, order));
    }

    pub(in crate::tools::notepad) fn show_days_question(&mut self, ui: &Ui, texts: &Texts) {
        let Some(mut question) = self.days_question.take() else {
            return;
        };
        // Verrouillée entre-temps, la note ne montre plus rien ici non plus.
        let note = self.note.as_mut().filter(|note| note.id == question.id);
        let Some(note) = note else { return };
        question.follow(&note.editing);
        let refusal = (question.plan.moved() == 0).then_some(&*texts.days_in_order);
        let buttons = [
            (End::Sort, &*texts.sort, refusal),
            (End::Cancel, &*texts.common().cancel, None),
        ];
        let mut chosen = None;
        let title = &texts.sort_days;
        let end = dialog::show_choices(ui.ctx(), title, WIDTH, buttons, End::Cancel, |ui| {
            ui.spacing_mut().item_spacing.y = LINE_GAP;
            question.show_choices(ui, texts);
            question.follow(&note.editing);
            question.show_plan(ui, texts);
            chosen = question.show_between(ui, texts, &note.editing);
        });
        if let Some(line) = chosen {
            note.editing.go_to(line);
            return note.editor.show_cursor();
        }
        match end {
            None => self.days_question = Some(question),
            Some(End::Cancel) => note.take_focus(),
            Some(End::Sort) => {
                note.editing.sort_days(question.part, question.order);
                note.editor.show_cursor();
                self.settings.days_order = question.order;
            }
        }
    }
}
