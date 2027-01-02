//! Les textes de l'outil, dans les deux langues (RG-60).

use std::sync::LazyLock;

use chrono::{DateTime, Datelike as _, Local, NaiveDate};

use super::domain::{
    export::ExportFormat,
    markdown::{
        note_format::FormatError,
        source::{Problem, ProblemKind},
    },
    notes::{
        keeping::Failure, note_files::ReadProblem, outside_file::FileFormat,
        protection::Protection, trash::Kept,
    },
    settings::{MemoryLimit, NotepadSettings, PinDelay, SizeLimit},
    shortcuts::{HeldKey, Shortcut},
    text::{
        block_height::BlockHeight,
        code_indent::CodeIndent,
        line_kind::LineKind,
        style::{Formatting, Highlight, Size, TextColor},
    },
};
use crate::{
    core::{
        code_colors::CodeLanguage,
        i18n::{ColorTexts, CommonTexts, FieldTexts, Language},
    },
    system::windows_identity::{Method, Obstacle, Verification},
};

#[cfg(test)]
#[path = "texts_test.rs"]
mod texts_test;

const FRENCH_SOURCE: &str = include_str!("../locales/fr.toml");
const ENGLISH_SOURCE: &str = include_str!("../locales/en.toml");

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
    pub journal: String,
    pub empty_note: String,
    pub paste_plain: String,
    pub copy_address: String,
    pub copy_link_text: String,
    pub new_note_help: String,
    pub hide_notes: String,
    pub show_notes: String,
    pub unreadable: String,
    close_tab: String,
    pub open_notes: String,
    pub all_notes: String,
    pub encrypt: String,
    pub stop_encrypting: String,
    pub encrypt_title: String,
    encrypt_text: String,
    pub encrypt_loss: String,
    encrypted_note: String,
    pub encrypt_file: String,
    pub encrypt_file_help: String,
    pub encrypt_with_windows: String,
    pub encrypt_with_windows_help: String,
    pub encrypt_with_windows_title: String,
    pub stop_asking_identity: String,
    identity_note: String,
    pub lock: String,
    pub unlock: String,
    locked_by_hello: String,
    locked_by_password: String,
    identity_message: String,
    pub method_question: String,
    hello_method: String,
    password_method: String,
    pub password_help: String,
    method_impossible: String,
    too_many_tries: String,
    not_configured: String,
    disabled_by_admin: String,
    absent_from_pc: String,
    needs_windows_11: String,
    windows_failed: String,
    pub other_method_title: String,
    pub other_method_help: String,
    use_hello: String,
    use_password: String,
    pub encryption_block: String,
    pub pin_delay: String,
    pub pin_delay_help: String,
    one_hour: String,
    hours: String,
    one_day: String,
    pub encryption_refused: String,
    pub export_is_clear: String,
    pub ordinary_copy: String,
    pub not_encrypted: String,
    pub undecipherable_note: String,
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
    kept_forever: String,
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
    /// RG-517 : `H1` à `H6`.
    pub size_titles: [String; Size::TITLES.len()],
    pub color: String,
    pub choose_color: String,
    pub no_color: String,
    pub highlight: String,
    pub choose_highlight: String,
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
    pub sort_days: String,
    pub sort_days_refused: String,
    pub days_order: String,
    pub oldest_first: String,
    pub newest_first: String,
    pub days_part: String,
    pub above_cursor: String,
    pub below_cursor: String,
    dated_accordions: String,
    same_date: String,
    dates_of_month: String,
    dates_of_year: String,
    dates: String,
    one_day_moves: String,
    days_move: String,
    pub days_in_order: String,
    one_nested_day: String,
    nested_days: String,
    one_between: String,
    between: String,
    line_and_text: String,
    pub sort: String,
    pub weekdays: [String; 7],
    pub months: [String; 12],
    pub accordion: String,
    pub task: String,
    pub bullet: String,
    pub quote: String,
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
    /// Dans l'ordre de `CodeLanguage::ALL`.
    languages: [String; CodeLanguage::ALL.len()],
    pub link: String,
    pub link_address: String,
    pub link_text: String,
    pub link_help: String,
    pub link_put: String,
    pub link_remove: String,
    pub link_copied: String,
    pub choose_language: String,
    pub language_of_block: String,
    pub code_copied: String,
    tab_size: String,
    indents: [String; CodeIndent::ALL.len()],
    pub format_json: String,
    json_incorrect: String,
    pub show_lines: String,
    pub show_fewer: String,
    pub visible_lines: String,
    pub reduces_block: String,
    pub show_source: String,
    pub leave_source: String,
    source_problem: String,
    unclosed_accordion: String,
    extra_accordion_end: String,
    missing_title: String,
    unclosed_title: String,
    bad_date: String,
    unknown_word: String,
    unknown_value: String,
    unclosed_tag: String,
    extra_tag_end: String,
    unclosed_code: String,
    pub search: String,
    pub previous_result: String,
    pub next_result: String,
    pub close_search: String,
    pub searching: String,
    one_result: String,
    results: String,
    result_of: String,
    pub search_everywhere: String,
    pub nothing_found: String,
    pub export: String,
    export_title: String,
    pub whole_note: String,
    pub selection: String,
    markdown_format: String,
    markdown_help: String,
    text_format: String,
    text_help: String,
    json_format: String,
    json_help: String,
    pub choose_place: String,
    exported: String,
    /// RG-566
    pub files_renamed: String,
    pub export_failed: String,
    pub open: String,
    pub open_help: String,
    /// RG-443 : dans la fenêtre de Windows.
    pub openable_files: String,
    open_title: String,
    pub import_copy: String,
    pub import_copy_help: String,
    pub open_in_place: String,
    open_in_place_markdown: String,
    open_in_place_text: String,
    saved_alone: String,
    saved_by_hand: String,
    pub open_in_place_on_network: String,
    outside_file: String,
    pub leave_list: String,
    pub drop_here: String,
    pub drop_one_file: String,
    pub drop_not_accepted: String,
    undecipherable_file: String,
    pub drop_read_only: String,
    paste_refused: String,
    pasted_as_is: String,
    pub to_do: String,
    pub tasks_left: String,
    pub tasks_of: String,
    pub tasks_to_do: String,
    pub back_to_note: String,
    pub no_task: String,
    pub out_of_accordions: String,
    pub alt: String,
    pub ctrl: String,
    pub shift: String,
    pub held_key: String,
    pub size_limit: String,
    pub size_limit_help: String,
    pub short_block: String,
    pub short_block_help: String,
    /// RG-747 : l'unité, pour 1 puis pour les autres nombres.
    pub line_unit: String,
    pub lines_unit: String,
    lines_shown: String,
    megabytes: String,
    /// RG-705 : les onglets des réglages, puis les titres de leurs blocs.
    pub writing_tab: String,
    pub styles_tab: String,
    pub files_tab: String,
    pub saving_block: String,
    /// RG-677, RG-690
    pub styles_block: String,
    pub styles_help: String,
    pub day_accordion: String,
    /// RG-746 : la première colonne de chaque tableau.
    pub element: String,
    pub title_level: String,
    pub titles_block: String,
    pub code_blocks: String,
    pub titles_help: String,
    pub title_bar: String,
    /// RG-688
    pub plain_zoom: String,
    pub keyboard_block: String,
    pub memory_block: String,
    pub storage_block: String,
    pub saves_notes: String,
    pub saves_notes_help: String,
    pub saves_files: String,
    pub saves_files_help: String,
    pub memory_limit: String,
    pub memory_limit_help: String,
    /// RG-621
    pub hidden_notes: String,
    pub hidden_notes_loss: String,
    pub keeps_unsaved: String,
    pub keeps_unsaved_help: String,
    pub converts: String,
    pub converts_help: String,
    pub trash_kept: String,
    pub trash_kept_help: String,
    days: String,
    always: String,
    pub notes_folder: String,
    notes_in_folder: String,
    one_note_in_folder: String,
    pub open_folder: String,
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
    pub waiting: String,
    pub no_backup: String,
    last_saved: String,
    pub save_help: String,
    unsaved_text: String,
    heavy_tabs: String,
    pub not_saved: String,
    pub read_only_folder: String,
    pub disk_full: String,
    pub write_failed: String,
    pub file_changed: String,
    pub one_character: String,
    pub characters: String,
    one_selected: String,
    selected: String,
    pub changed_outside: String,
    pub keep_mine: String,
    pub keep_mine_help: String,
    pub take_file: String,
    pub take_file_help: String,
    pub not_a_note: String,
    pub newer_note: String,
    pub unreachable_note: String,
    pub not_text: String,
    pub unreachable_file: String,
    closing: String,
    closing_many: String,
    /// RG-741 : les titres des groupes de couleurs.
    pub text_colors: String,
    pub highlight_colors: String,
    pub code_colors: String,
    pub accordion_colors: String,
    /// RG-603
    pub theme_colors: ColorTexts,
}
}

impl Texts {
    pub fn of(language: Language) -> &'static Self {
        match language {
            Language::French => &FRENCH,
            Language::English => &ENGLISH,
        }
    }

    /// Les textes qui ont le même sens dans toute l'appli.
    pub fn common(&self) -> &'static CommonTexts {
        &self.language.texts().common
    }

    /// Les textes communs à tous les champs, dans la même langue.
    pub fn fields(&self) -> &'static FieldTexts {
        &self.language.texts().fields
    }

    // --- Notes et corbeille (RG-352, RG-414) ---

    pub fn note_name(&self, number: u32) -> String {
        self.note_name.replace("{number}", &number.to_string())
    }

    /// Le numéro d'un nom donné par l'outil, dans cette langue.
    pub fn note_number(&self, name: &str) -> Option<u32> {
        let (start, end) = self.note_name.split_once("{number}")?;
        name.strip_prefix(start)?.strip_suffix(end)?.parse().ok()
    }

    pub fn note_copy(&self, name: &str) -> String {
        self.common().copy_name.replace("{name}", name)
    }

    /// RG-350 : l'âge d'une note, ou sa date au bout d'un jour.
    pub fn modified_at(&self, at: i64, now: i64) -> String {
        self.language.texts().gaps.age(at, now)
    }

    pub fn close_tab(&self, name: &str) -> String {
        self.close_tab.replace("{name}", name)
    }

    /// RG-431 : rien, elle est gardée sans limite.
    pub fn days_left(&self, count: Option<i64>) -> String {
        let Some(count) = count else {
            return self.kept_forever.clone();
        };
        // La durée peut finir pendant que la corbeille est affichée.
        let count = usize::try_from(count).unwrap_or(0);
        self.counted(count, &self.one_day_left, &self.days_left)
    }

    pub fn delete_pinned(&self, name: &str) -> String {
        self.delete_pinned.replace("{name}", name)
    }

    pub fn encrypt_text(&self, name: &str) -> String {
        self.encrypt_text.replace("{name}", name)
    }

    /// RG-522 : dans la liste, avec son âge.
    pub fn protected_note(&self, protection: Protection, age: String) -> String {
        match protection {
            Protection::None => age,
            Protection::Encrypted => self.encrypted_note.replace("{age}", &age),
            Protection::Hello | Protection::Password => self.identity_note.replace("{age}", &age),
        }
    }

    /// Ce que Windows affiche au-dessus de sa demande.
    pub fn identity_message(&self, name: &str) -> String {
        self.identity_message.replace("{name}", name)
    }

    /// RG-758
    pub fn method_name(&self, method: Method) -> &str {
        match method {
            Method::Hello => &self.hello_method,
            Method::Password => &self.password_method,
        }
    }

    /// RG-758 : pourquoi une méthode est grisée.
    pub fn obstacle(&self, obstacle: Obstacle) -> &str {
        match obstacle {
            Obstacle::NotConfigured => &self.not_configured,
            Obstacle::Disabled => &self.disabled_by_admin,
            Obstacle::Absent => &self.absent_from_pc,
            Obstacle::OldWindows => &self.needs_windows_11,
            Obstacle::Failed => &self.windows_failed,
        }
    }

    /// RG-763, RG-764
    pub fn identity_problem(&self, method: Method, problem: Verification) -> String {
        let Verification::Impossible(obstacle) = problem else {
            return self.too_many_tries.clone();
        };
        let text = &self.method_impossible;
        text.replace("{method}", self.method_name(method))
            .replace("{reason}", self.obstacle(obstacle))
    }

    /// RG-764
    pub fn use_method(&self, method: Method) -> &str {
        match method {
            Method::Hello => &self.use_hello,
            Method::Password => &self.use_password,
        }
    }

    /// RG-759 : le message nomme la méthode de la note.
    pub fn locked_note(&self, method: Method) -> &str {
        match method {
            Method::Hello => &self.locked_by_hello,
            Method::Password => &self.locked_by_password,
        }
    }

    /// RG-567 : en heures, ou en jours si le compte est rond.
    pub fn delay_name(&self, delay: PinDelay) -> String {
        let hours = delay.hours();
        let (count, one, many) = if hours.is_multiple_of(24) {
            (hours / 24, &self.one_day, &self.days)
        } else {
            (hours, &self.one_hour, &self.hours)
        };
        let text = if count == 1 { one } else { many };
        text.replace("{count}", &count.to_string())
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
        match size.title_level() {
            Some(level) => &self.size_titles[level - 1],
            None if size == Size::Small => &self.size_small,
            None => &self.size_normal,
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

    /// RG-441
    pub fn indent_name(&self, indent: CodeIndent) -> &str {
        let names = CodeIndent::ALL.iter().zip(&self.indents);
        let mut names = names.filter(|(known, _)| **known == indent);
        names.next().map_or("", |(_, name)| name)
    }

    pub fn indent_label(&self, size: &str) -> String {
        self.tab_size.replace("{size}", size)
    }

    /// RG-442
    pub fn json_incorrect(&self, line: usize) -> String {
        self.json_incorrect.replace("{line}", &line.to_string())
    }

    /// RG-401
    pub fn kind_name(&self, kind: &LineKind) -> &str {
        match kind {
            LineKind::Accordion(_) => &self.accordion,
            LineKind::Task { .. } => &self.task,
            LineKind::Bullet => &self.bullet,
            LineKind::Quote => &self.quote,
            LineKind::Text | LineKind::Code(_) => &self.code_block,
        }
    }

    // --- Dates (RG-340) ---

    pub fn day_title(&self, date: NaiveDate) -> String {
        let weekday = date.weekday().num_days_from_monday() as usize;
        let day = self.day(date);
        let title = self.day_title.replace("{weekday}", &self.weekdays[weekday]);
        let title = title.replace("{month}", self.month(date));
        let title = title.replace("{day}", &day);
        title.replace("{year}", &date.year().to_string())
    }

    pub fn month_title(&self, date: NaiveDate) -> String {
        format!("{} {}", self.month(date), date.year())
    }

    /// RG-787 : « 12 accordéons datés, du 3 au 23 décembre 2026 ».
    pub fn dated_accordions(&self, count: usize, first: NaiveDate, last: NaiveDate) -> String {
        let is_same_year = first.year() == last.year();
        let dates = if first == last {
            &self.same_date
        } else if is_same_year && first.month() == last.month() {
            &self.dates_of_month
        } else if is_same_year {
            &self.dates_of_year
        } else {
            &self.dates
        };
        let mut text = self.dated_accordions.replace("{dates}", dates);
        for (date, names) in [
            (first, ["{day}", "{month}", "{year}"]),
            (last, ["{last_day}", "{last_month}", "{last_year}"]),
        ] {
            let [day, month, year] = names;
            text = text.replace(day, &self.day(date));
            text = text.replace(month, self.month(date));
            text = text.replace(year, &date.year().to_string());
        }
        text.replace("{count}", &count.to_string())
    }

    /// RG-787
    pub fn days_move(&self, count: usize) -> String {
        self.counted(count, &self.one_day_moves, &self.days_move)
    }

    /// RG-789
    pub fn nested_days(&self, count: usize) -> String {
        self.counted(count, &self.one_nested_day, &self.nested_days)
    }

    /// RG-791
    pub fn between(&self, count: usize) -> String {
        self.counted(count, &self.one_between, &self.between)
    }

    /// RG-791 : le numéro affiché dans la marge de la note (fix-0020).
    pub fn line_and_text(&self, line: usize, text: &str) -> String {
        let whole = self
            .line_and_text
            .replace("{line}", &(line + 1).to_string());
        whole.replace("{text}", text)
    }

    fn day(&self, date: NaiveDate) -> String {
        match date.day() {
            1 => self.first_day.clone(),
            day => day.to_string(),
        }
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

    /// RG-671
    pub fn visible_lines(&self, count: usize) -> String {
        self.visible_lines.replace("{count}", &count.to_string())
    }

    /// RG-671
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

    pub fn language_name(&self, language: CodeLanguage) -> &str {
        let at = CodeLanguage::ALL.iter().position(|each| *each == language);
        &self.languages[at.unwrap_or_default()]
    }

    /// RG-465 : quelle erreur, et à quelle ligne.
    pub fn source_problem(&self, problem: Problem) -> String {
        let text = match problem.kind {
            ProblemKind::OpenAccordion => &self.unclosed_accordion,
            ProblemKind::ExtraAccordionEnd => &self.extra_accordion_end,
            ProblemKind::NoTitle => &self.missing_title,
            ProblemKind::OpenTitle => &self.unclosed_title,
            ProblemKind::BadDate => &self.bad_date,
            ProblemKind::UnknownWord => &self.unknown_word,
            ProblemKind::UnknownValue => &self.unknown_value,
            ProblemKind::OpenTag => &self.unclosed_tag,
            ProblemKind::ExtraTagEnd => &self.extra_tag_end,
            ProblemKind::OpenCode => &self.unclosed_code,
        };
        let line = (problem.line + 1).to_string();
        let whole = self.source_problem.replace("{line}", &line);
        whole.replace("{problem}", text)
    }

    // --- Recherche (RG-426, RG-427) ---

    /// `is_cut` : il y en a peut-être davantage.
    pub fn results(&self, count: usize, is_cut: bool) -> String {
        let text = self.counted(count, &self.one_result, &self.results);
        if is_cut {
            text.replace(&count.to_string(), &self.cut_count(count))
        } else {
            text
        }
    }

    pub fn result_of(&self, current: usize, count: usize, is_cut: bool) -> String {
        let count = if is_cut {
            self.cut_count(count)
        } else {
            count.to_string()
        };
        let text = self.result_of.replace("{count}", &count);
        text.replace("{current}", &current.to_string())
    }

    /// « 10 000+ »
    fn cut_count(&self, count: usize) -> String {
        let separator = match self.language {
            // Une espace qui ne passe pas à la ligne.
            Language::French => "\u{a0}",
            Language::English => ",",
        };
        format!("{}{separator}{:03}+", count / 1000, count % 1000)
    }

    // --- Export (RG-366) ---

    pub fn export_title(&self, name: &str) -> String {
        self.export_title.replace("{name}", name)
    }

    /// RG-443
    pub fn open_title(&self, name: &str) -> String {
        self.open_title.replace("{name}", name)
    }

    /// RG-445, RG-450 : ce que devient un fichier modifié sur place.
    pub fn open_in_place_help(&self, format: FileFormat, is_automatic: bool) -> String {
        let help = match format {
            FileFormat::Markdown => &self.open_in_place_markdown,
            FileFormat::Text => &self.open_in_place_text,
        };
        let saving = if is_automatic {
            &self.saved_alone
        } else {
            &self.saved_by_hand
        };
        help.replace("{saving}", saving)
    }

    /// RG-445 : dans la liste, avec son âge.
    pub fn outside_file(&self, age: &str) -> String {
        self.outside_file.replace("{age}", age)
    }

    pub fn exported(&self, name: &str) -> String {
        self.exported.replace("{name}", name)
    }

    pub fn format_name(&self, format: ExportFormat) -> &str {
        match format {
            ExportFormat::Markdown => &self.markdown_format,
            ExportFormat::Text => &self.text_format,
            ExportFormat::Json => &self.json_format,
        }
    }

    /// Ce que le format garde, et ce qu'il perd.
    pub fn format_help(&self, format: ExportFormat) -> &str {
        match format {
            ExportFormat::Markdown => &self.markdown_help,
            ExportFormat::Text => &self.text_help,
            ExportFormat::Json => &self.json_help,
        }
    }

    // --- Réglages (F-75) ---

    /// RG-369 : `limit` en Mo.
    /// RG-783
    pub fn pasted_as_is(&self, problem: Problem) -> String {
        let problem = self.source_problem(problem);
        self.pasted_as_is.replace("{problem}", &problem)
    }

    pub fn paste_refused(&self, limit: usize) -> String {
        self.paste_refused.replace("{count}", &limit.to_string())
    }

    pub fn limit_name(&self, limit: SizeLimit) -> String {
        self.megabytes_name(limit.megabytes())
    }

    /// RG-459
    pub fn memory_name(&self, limit: MemoryLimit) -> String {
        self.megabytes_name(limit.megabytes())
    }

    fn megabytes_name(&self, megabytes: Option<usize>) -> String {
        match megabytes {
            Some(count) => self.megabytes.replace("{count}", &count.to_string()),
            None => self.common().no_limit.clone(),
        }
    }

    pub fn block_height_name(&self, height: BlockHeight) -> String {
        let count = height.lines().to_string();
        self.lines_shown.replace("{count}", &count)
    }

    pub fn kept_name(&self, kept: Kept) -> String {
        match kept.days() {
            Some(count) => self.days.replace("{count}", &count.to_string()),
            None => self.always.clone(),
        }
    }

    /// Le nombre de notes et leur taille. Rien tant qu'elles ne sont pas mesurées.
    pub fn notes_in_folder(&self, measured: Option<(usize, u64)>) -> String {
        let Some((count, size)) = measured else {
            return self.common().opening.clone();
        };
        let size = usize::try_from(size).unwrap_or(usize::MAX);
        let text = self.counted(count, &self.one_note_in_folder, &self.notes_in_folder);
        text.replace("{size}", &self.fields().size(size))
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
        let has_shift = shortcut.has_shift(key);
        let Some(key) = self.key_name(key) else {
            return name.to_owned();
        };
        let letter = shortcut.letter();
        if has_shift {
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
            Failure::NotEncrypted => &self.not_encrypted,
            Failure::Locked(method) => self.locked_note(method),
        }
    }

    /// RG-356 : avec la raison.
    pub fn not_saved(&self, failure: Failure) -> String {
        self.not_saved.replace("{reason}", self.reason(failure))
    }

    /// RG-452 : à l'heure du PC.
    pub fn last_saved(&self, at: i64) -> String {
        let date = DateTime::from_timestamp(at, 0).unwrap_or_default();
        let date = date
            .with_timezone(&Local)
            .format(&self.common().date_format);
        self.last_saved.replace("{date}", &date.to_string())
    }

    /// RG-457
    pub fn unsaved_text(&self, name: &str) -> String {
        self.unsaved_text.replace("{name}", name)
    }

    /// RG-460 : la taille des notes ouvertes, puis la limite.
    pub fn heavy_tabs(&self, bytes: usize, limit: usize) -> String {
        let text = self
            .heavy_tabs
            .replace("{size}", &self.fields().size(bytes));
        text.replace("{limit}", &self.fields().size(limit))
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

    /// RG-586
    pub fn selected(&self, count: usize, characters: usize) -> String {
        let text = self.counted(count, &self.one_selected, &self.selected);
        text.replace("{characters}", &self.characters(characters))
    }

    /// RG-577 : sous le nom d'une note. Sans taille tant qu'elle n'a pas de fichier.
    pub fn age_and_size(&self, age: String, bytes: Option<usize>) -> String {
        match bytes {
            Some(bytes) => format!("{age} · {}", self.fields().size(bytes)),
            None => age,
        }
    }

    fn counted(&self, count: usize, one: &str, many: &str) -> String {
        // En français, zéro est au singulier. En anglais, il est au pluriel.
        let is_one = count == 1 || (count == 0 && self.language == Language::French);
        let text = if is_one { one } else { many };
        text.replace("{count}", &count.to_string())
    }

    /// Ce qui s'est passé et quoi faire (RG-16).
    /// `is_outside` : un fichier `.md` ou `.txt`, et non une note.
    pub fn read_problem(&self, problem: ReadProblem, is_outside: bool) -> &str {
        match problem {
            ReadProblem::NotText => &self.not_text,
            ReadProblem::Locked(method) => self.locked_note(method),
            ReadProblem::Format(FormatError::Undecipherable) if is_outside => {
                &self.undecipherable_file
            }
            ReadProblem::Unreachable if is_outside => &self.unreachable_file,
            ReadProblem::Format(FormatError::NotANote) => &self.not_a_note,
            ReadProblem::Format(FormatError::Newer) => &self.newer_note,
            ReadProblem::Format(FormatError::Undecipherable) => &self.undecipherable_note,
            ReadProblem::Unreachable => &self.unreachable_note,
        }
    }
}

/// Le fichier fait partie de l'exe et les tests le vérifient : une erreur ici est un bug.
fn built_in(source: &str) -> Texts {
    parse(source).expect("built-in locale file is valid")
}
