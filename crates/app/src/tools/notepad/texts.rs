//! Les textes de l'outil, dans les deux langues (RG-60).

use std::sync::LazyLock;

use chrono::{Datelike as _, NaiveDate};

use super::domain::{
    keeping::Failure,
    line_kind::LineKind,
    note_files::ReadProblem,
    note_format::FormatError,
    settings::NotepadSettings,
    shortcuts::{HeldKey, Shortcut},
    style::{Formatting, Highlight, Size, TextColor},
};
use crate::core::i18n::{FieldTexts, Language};

#[cfg(test)]
#[path = "texts_test.rs"]
mod texts_test;

const FRENCH_SOURCE: &str = include_str!("locales/fr.toml");
const ENGLISH_SOURCE: &str = include_str!("locales/en.toml");

static FRENCH: LazyLock<Texts> = LazyLock::new(|| built_in(FRENCH_SOURCE));
static ENGLISH: LazyLock<Texts> = LazyLock::new(|| built_in(ENGLISH_SOURCE));

crate::locale_texts! {
/// Un texte absent ou en trop dans un fichier est une erreur. `{mot}` est remplacé à l'affichage.
pub struct Texts {
    /// Celle du fichier : elle donne aussi les textes communs.
    pub language: Language,
    pub name: String,
    pub description: String,
    pub note: String,
    note_name: String,
    note_copy: String,
    pub journal: String,
    pub empty_note: String,
    pub opening: String,
    pub paste_plain: String,
    pub new_note: String,
    pub new_note_help: String,
    pub hide_notes: String,
    pub show_notes: String,
    pub unreadable: String,
    close_tab: String,
    pub rename: String,
    pub duplicate: String,
    pub pin: String,
    pub unpin: String,
    pub delete: String,
    pub no_note: String,
    pub no_tab: String,
    pub note_removed: String,
    pub action_failed: String,
    pub trash: String,
    pub empty_trash: String,
    pub no_removed_note: String,
    pub restore: String,
    pub erase: String,
    one_day_left: String,
    days_left: String,
    pub cancel: String,
    pub delete_pinned_title: String,
    delete_pinned: String,
    delete_for_good: String,
    pub delete_title: String,
    pub erase_title: String,
    erase_text: String,
    pub empty_trash_title: String,
    empty_trash_text: String,
    pub bold: String,
    pub bold_letter: String,
    pub italic: String,
    pub italic_letter: String,
    pub underline: String,
    pub underline_letter: String,
    pub strike: String,
    pub strike_letter: String,
    pub code: String,
    pub size: String,
    pub size_small: String,
    pub size_normal: String,
    pub size_large: String,
    pub size_title: String,
    pub color: String,
    pub choose_color: String,
    pub no_color: String,
    pub highlight: String,
    pub choose_highlight: String,
    pub no_highlight: String,
    pub red: String,
    pub orange: String,
    pub yellow: String,
    pub green: String,
    pub blue: String,
    pub gray: String,
    pub today: String,
    pub today_help: String,
    pub other_day: String,
    pub yesterday: String,
    pub tomorrow: String,
    pub pick_day: String,
    pub previous_month: String,
    pub next_month: String,
    pub day_title: String,
    pub first_day: String,
    pub weekdays: [String; 7],
    pub months: [String; 12],
    pub accordion: String,
    pub task: String,
    pub bullet: String,
    pub code_block: String,
    pub empty_title: String,
    pub fold: String,
    pub unfold: String,
    pub move_up: String,
    pub move_down: String,
    pub remove: String,
    pub removed: String,
    pub undo: String,
    pub one_line: String,
    pub lines: String,
    pub plain_text: String,
    pub copy_code: String,
    pub code_copied: String,
    pub enlarge: String,
    pub reduce: String,
    pub show_lines: String,
    pub show_fewer: String,
    pub to_do: String,
    pub tasks_left: String,
    pub tasks_of: String,
    pub tasks_to_do: String,
    pub all_tasks: String,
    pub back_to_note: String,
    pub no_task: String,
    pub out_of_accordions: String,
    pub alt: String,
    pub ctrl: String,
    pub shift: String,
    pub held_key: String,
    pub shortcut_key: String,
    pub shortcut_key_help: String,
    pub shortcuts_off: String,
    pub move_key: String,
    pub move_key_help: String,
    pub move_off: String,
    pub help: String,
    pub typing_page: String,
    pub gesture_page: String,
    /// Le geste, puis son effet. `{key}` et `{move_key}` : les touches choisies dans les réglages.
    gestures: Vec<[String; 2]>,
    pub gesture_notes: Vec<String>,
    pub typed: String,
    pub obtained: String,
    pub sample: String,
    pub unchanged: String,
    pub line_start_help: String,
    pub mark_help: String,
    pub undo_help: String,
    pub saved: String,
    pub saving: String,
    pub not_saved: String,
    pub read_only_folder: String,
    pub disk_full: String,
    pub write_failed: String,
    pub file_changed: String,
    pub one_character: String,
    pub characters: String,
    pub changed_outside: String,
    pub keep_mine: String,
    pub keep_mine_help: String,
    pub take_file: String,
    pub take_file_help: String,
    pub not_a_note: String,
    pub newer_note: String,
    pub unreachable_note: String,
    closing: String,
    closing_many: String,
}
}

impl Texts {
    pub fn of(language: Language) -> &'static Self {
        match language {
            Language::French => &FRENCH,
            Language::English => &ENGLISH,
        }
    }

    /// Les textes communs à tous les champs, dans la même langue.
    pub fn fields(&self) -> &'static FieldTexts {
        &self.language.texts().fields
    }

    // --- Notes, onglets et corbeille (RG-352, RG-414) ---

    pub fn note_name(&self, number: u32) -> String {
        self.note_name.replace("{number}", &number.to_string())
    }

    /// Le numéro d'un nom donné par l'outil, dans cette langue.
    pub fn note_number(&self, name: &str) -> Option<u32> {
        let (start, end) = self.note_name.split_once("{number}")?;
        name.strip_prefix(start)?.strip_suffix(end)?.parse().ok()
    }

    pub fn note_copy(&self, name: &str) -> String {
        self.note_copy.replace("{name}", name)
    }

    /// RG-350 : l'âge d'une note, ou sa date au bout d'un jour.
    pub fn modified_at(&self, at: i64, now: i64) -> String {
        self.language.texts().gaps.age(at, now)
    }

    pub fn close_tab(&self, name: &str) -> String {
        self.close_tab.replace("{name}", name)
    }

    pub fn days_left(&self, count: i64) -> String {
        // La durée peut finir pendant que la corbeille est affichée.
        let count = usize::try_from(count).unwrap_or(0);
        self.counted(count, &self.one_day_left, &self.days_left)
    }

    pub fn delete_pinned(&self, name: &str) -> String {
        self.delete_pinned.replace("{name}", name)
    }

    pub fn delete_for_good(&self, name: &str) -> String {
        self.delete_for_good.replace("{name}", name)
    }

    pub fn erase_text(&self, name: &str) -> String {
        self.erase_text.replace("{name}", name)
    }

    pub fn empty_trash_text(&self, count: usize) -> String {
        self.empty_trash_text.replace("{count}", &count.to_string())
    }

    pub fn size_name(&self, size: Size) -> &str {
        match size {
            Size::Small => &self.size_small,
            Size::Normal => &self.size_normal,
            Size::Large => &self.size_large,
            Size::Title => &self.size_title,
        }
    }

    pub fn color_name(&self, color: TextColor) -> &str {
        match color {
            TextColor::Red => &self.red,
            TextColor::Orange => &self.orange,
            TextColor::Green => &self.green,
            TextColor::Blue => &self.blue,
            TextColor::Gray => &self.gray,
        }
    }

    pub fn highlight_name(&self, highlight: Highlight) -> &str {
        match highlight {
            Highlight::Yellow => &self.yellow,
            Highlight::Green => &self.green,
            Highlight::Blue => &self.blue,
            Highlight::Red => &self.red,
        }
    }

    /// RG-401
    pub fn kind_name(&self, kind: &LineKind) -> &str {
        match kind {
            LineKind::Accordion(_) => &self.accordion,
            LineKind::Task { .. } => &self.task,
            LineKind::Bullet => &self.bullet,
            LineKind::Text | LineKind::Code(_) => &self.code_block,
        }
    }

    // --- Dates (RG-340) ---

    pub fn day_title(&self, date: NaiveDate) -> String {
        let weekday = date.weekday().num_days_from_monday() as usize;
        let day = match date.day() {
            1 => self.first_day.clone(),
            day => day.to_string(),
        };
        let title = self.day_title.replace("{weekday}", &self.weekdays[weekday]);
        let title = title.replace("{month}", self.month(date));
        let title = title.replace("{day}", &day);
        title.replace("{year}", &date.year().to_string())
    }

    pub fn month_title(&self, date: NaiveDate) -> String {
        format!("{} {}", self.month(date), date.year())
    }

    fn month(&self, date: NaiveDate) -> &str {
        &self.months[date.month0() as usize]
    }

    // --- Accordéons et tâches ---

    /// Le nom de la flèche d'un accordéon : ce que fait un clic.
    pub fn fold(&self, is_open: bool, title: &str) -> String {
        let name = if is_open { &self.fold } else { &self.unfold };
        let title = if title.is_empty() {
            &self.empty_title
        } else {
            title
        };
        name.replace("{title}", title)
    }

    /// RG-337
    pub fn lines(&self, count: usize) -> String {
        self.counted(count, &self.one_line, &self.lines)
    }

    /// RG-344
    pub fn show_lines(&self, count: usize) -> String {
        self.show_lines.replace("{count}", &count.to_string())
    }

    /// RG-373
    pub fn to_do(&self, count: usize) -> String {
        self.to_do.replace("{count}", &count.to_string())
    }

    pub fn tasks_of(&self, name: &str) -> String {
        self.tasks_of.replace("{name}", name)
    }

    // --- Raccourcis (RG-370, RG-397) ---

    fn key_name(&self, key: HeldKey) -> Option<&str> {
        match key {
            HeldKey::Alt => Some(&self.alt),
            HeldKey::Ctrl => Some(&self.ctrl),
            HeldKey::Off => None,
        }
    }

    /// L'info-bulle d'un bouton.
    pub fn with_shortcut(&self, name: &str, key: HeldKey, shortcut: Shortcut) -> String {
        let Some(key) = self.key_name(key) else {
            return name.to_owned();
        };
        let letter = shortcut.letter();
        if shortcut.has_shift() {
            format!("{name} ({key} + {} + {letter})", self.shift)
        } else {
            format!("{name} ({key} + {letter})")
        }
    }

    /// RG-371 : dans la barre du bas.
    pub fn held_key_help(&self, key: HeldKey) -> String {
        let key = self.key_name(key).unwrap_or_default();
        self.held_key.replace("{key}", key)
    }

    /// RG-413 : les gestes de l'aide, sans ceux que les réglages désactivent (RG-397, RG-398).
    pub fn gestures(&self, settings: &NotepadSettings) -> Vec<(String, &str)> {
        let keys = [
            ("{key}", settings.shortcut_key),
            ("{move_key}", settings.move_key),
        ];
        let gestures = self.gestures.iter().filter_map(|[gesture, effect]| {
            let used = keys.iter().find(|(word, _)| gesture.contains(word));
            let gesture = match used {
                Some((word, key)) => gesture.replace(word, self.key_name(*key)?),
                None => gesture.clone(),
            };
            Some((gesture, effect.as_str()))
        });
        gestures.collect()
    }

    pub fn formatting_name(&self, formatting: Formatting) -> String {
        let name = match formatting {
            Formatting::Bold => &self.bold,
            Formatting::Italic => &self.italic,
            Formatting::Underline => &self.underline,
            Formatting::Strike => &self.strike,
            Formatting::Code => &self.code,
            Formatting::Color(_) => &self.color,
            Formatting::Highlight(_) => &self.highlight,
            Formatting::Size(size) => return format!("{} : {}", self.size, self.size_name(size)),
        };
        name.clone()
    }

    fn reason(&self, failure: Failure) -> &str {
        match failure {
            Failure::ReadOnlyFolder => &self.read_only_folder,
            Failure::DiskFull => &self.disk_full,
            Failure::Other => &self.write_failed,
            Failure::ChangedOutside => &self.file_changed,
        }
    }

    /// RG-356 : avec la raison.
    pub fn not_saved(&self, failure: Failure) -> String {
        self.not_saved.replace("{reason}", self.reason(failure))
    }

    /// RG-357 : la raison de chaque note qui serait perdue.
    pub fn closing(&self, failures: &[Failure]) -> Option<String> {
        match failures {
            [] => None,
            [failure] => Some(self.closing.replace("{reason}", self.reason(*failure))),
            many => {
                let count = many.len().to_string();
                Some(self.closing_many.replace("{count}", &count))
            }
        }
    }

    pub fn characters(&self, count: usize) -> String {
        self.counted(count, &self.one_character, &self.characters)
    }

    fn counted(&self, count: usize, one: &str, many: &str) -> String {
        // En français, zéro est au singulier. En anglais, il est au pluriel.
        let is_one = count == 1 || (count == 0 && self.language == Language::French);
        let text = if is_one { one } else { many };
        text.replace("{count}", &count.to_string())
    }

    /// Ce qui s'est passé et quoi faire (RG-16).
    pub fn read_problem(&self, problem: ReadProblem) -> &str {
        match problem {
            ReadProblem::Format(FormatError::NotANote) => &self.not_a_note,
            ReadProblem::Format(FormatError::Newer) => &self.newer_note,
            ReadProblem::Unreachable => &self.unreachable_note,
        }
    }
}

/// Le fichier fait partie de l'exe et les tests le vérifient : une erreur ici est un bug.
fn built_in(source: &str) -> Texts {
    parse(source).expect("built-in locale file is valid")
}
