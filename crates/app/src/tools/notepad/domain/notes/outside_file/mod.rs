//! Un fichier `.md` ou `.txt` hors du dossier de l'appli (F-78) : lire son texte, et le réécrire sans
//! changer ce que je n'ai pas touché (RG-445). Sans egui (RG-19).

use std::{path::Path, sync::Arc};

use crate::tools::notepad::domain::{
    markdown::markdown_reader,
    shortcuts::Shortcut,
    text::{line::Line, line_kind::LineKind, note_text::Lines},
};

mod markdown_lines;

#[cfg(test)]
#[path = "outside_file_test.rs"]
mod outside_file_test;

/// Ce que la fenêtre de Windows propose (RG-443).
pub const EXTENSIONS: [&str; 4] = ["md", "markdown", "txt", NOTE_EXTENSION];
/// RG-781 : une note préparée ailleurs. Elle n'est jamais modifiée sur place.
const NOTE_EXTENSION: &str = "ngbmd";
const BYTE_ORDER_MARK: &str = "\u{feff}";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileFormat {
    Markdown,
    Text,
}

/// Où est ce fichier, et ce qu'il est.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutsideFile {
    /// Un texte, et non un `PathBuf` : il est écrit dans `index.json`.
    pub path: String,
    pub format: FileFormat,
}

/// RG-781
pub fn is_note(path: &Path) -> bool {
    let extension = path.extension().unwrap_or_default();
    extension.eq_ignore_ascii_case(NOTE_EXTENSION)
}

impl FileFormat {
    /// D'après l'extension. Tout ce qui n'est pas du Markdown est un texte brut.
    pub fn of(path: &Path) -> Self {
        let extension = path.extension().unwrap_or_default().to_string_lossy();
        if extension.eq_ignore_ascii_case("txt") {
            Self::Text
        } else {
            Self::Markdown
        }
    }

    /// RG-453 : la fenêtre de Windows filtre d'elle-même, pas un fichier déposé.
    pub fn is_accepted(path: &Path) -> bool {
        let extension = path.extension().unwrap_or_default().to_string_lossy();
        EXTENSIONS
            .iter()
            .any(|accepted| extension.eq_ignore_ascii_case(accepted))
    }

    /// RG-444 : ce qui devient une note, ou un export. Un `.txt` y est un texte, pas un bloc de code.
    pub fn as_note(self, lines: Lines) -> Lines {
        if self == Self::Markdown {
            return lines;
        }
        let lines = lines.iter().map(|line| Arc::new(Line::plain(line.text())));
        lines.collect()
    }

    /// RG-446 : ce que ce format sait garder.
    pub fn allows(self, shortcut: Shortcut) -> bool {
        match shortcut {
            Shortcut::Search | Shortcut::Export | Shortcut::TasksLeft | Shortcut::NewNote => true,
            Shortcut::Today
            | Shortcut::DayMenu
            | Shortcut::SizeMenu
            | Shortcut::Color
            | Shortcut::ColorMenu
            | Shortcut::Highlight
            | Shortcut::HighlightMenu
            | Shortcut::Accordion => false,
            _ => self == Self::Markdown,
        }
    }
}

impl OutsideFile {
    /// Rien si le chemin ne peut pas s'écrire dans `index.json`.
    pub fn new(path: &Path) -> Option<Self> {
        Some(Self {
            path: path.to_str()?.to_owned(),
            format: FileFormat::of(path),
        })
    }

    pub fn path(&self) -> &Path {
        Path::new(&self.path)
    }

    pub fn name(&self) -> String {
        let name = self.path().file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }
}

/// Le texte d'un fichier tel qu'il a été lu.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Original {
    has_mark: bool,
    /// Sans les `\r` de Windows.
    text: String,
    /// Pour chaque ligne : elle finissait par `\r\n`.
    endings: Vec<bool>,
}

impl Original {
    /// RG-448 : rien si ce n'est pas du texte en UTF-8.
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let whole = str::from_utf8(bytes).ok()?;
        if whole.contains('\0') {
            return None;
        }
        let text = whole.strip_prefix(BYTE_ORDER_MARK);
        let has_mark = text.is_some();
        let text = text.unwrap_or(whole);
        let lines = text.split('\n');
        let endings = lines.map(|line| line.ends_with('\r')).collect();
        // Les `\r` seuls, d'un très ancien Mac, restent dans leur ligne.
        Some(Self {
            has_mark,
            text: text.replace("\r\n", "\n"),
            endings,
        })
    }

    /// Une ligne nouvelle finit comme la première du fichier.
    fn is_windows(&self) -> bool {
        self.endings.first().copied().unwrap_or_default()
    }

    /// Ce qui s'affiche quand le fichier est modifié sur place. RG-446 : un `.txt` est un bloc de texte brut.
    pub fn lines(&self, format: FileFormat) -> Lines {
        match format {
            FileFormat::Markdown => self.copy(format),
            FileFormat::Text => {
                let next = LineKind::CODE.next();
                let lines = self.text.split('\n').enumerate().map(|(at, text)| {
                    let kind = if at == 0 { &LineKind::CODE } else { &next };
                    Arc::new(Line::plain(text).with(kind.clone(), 0))
                });
                lines.collect()
            }
        }
    }

    /// RG-444 : le contenu d'une nouvelle note.
    pub fn copy(&self, format: FileFormat) -> Lines {
        match format {
            FileFormat::Markdown => markdown_reader::read_lines(&self.text),
            FileFormat::Text => {
                let lines = self.text.split('\n');
                lines.map(|text| Arc::new(Line::plain(text))).collect()
            }
        }
    }

    /// RG-464 : le texte exact de ce fichier Markdown pour ces lignes, sans les `\r` de Windows. `from` : le
    /// texte d'où elles viennent, si ce n'est pas celui du disque.
    pub fn markdown(&self, lines: &Lines, from: Option<&str>) -> String {
        let written = markdown_lines::write(from.unwrap_or(&self.text), lines);
        let texts: Vec<String> = written.into_iter().map(|line| line.text).collect();
        texts.join("\n")
    }

    /// RG-445 : le fichier à écrire pour ces lignes.
    pub fn write(&self, lines: &Lines, format: FileFormat) -> Vec<u8> {
        let written = match format {
            FileFormat::Markdown => markdown_lines::write(&self.text, lines),
            FileFormat::Text => self.text_lines(lines),
        };
        let mut out = String::with_capacity(self.text.len() + self.text.len() / 8);
        if self.has_mark {
            out.push_str(BYTE_ORDER_MARK);
        }
        let last = written.len().saturating_sub(1);
        let old_last = self.endings.len().saturating_sub(1);
        for (at, line) in written.iter().enumerate() {
            out.push_str(&line.text);
            if at < last {
                // La dernière ligne du fichier d'origine n'avait pas de fin.
                let known = line.source.filter(|source| *source < old_last);
                let is_windows = known.map_or(self.is_windows(), |source| self.endings[source]);
                out.push_str(if is_windows { "\r\n" } else { "\n" });
            }
        }
        out.into_bytes()
    }

    fn text_lines(&self, lines: &Lines) -> Vec<Written> {
        let old: Vec<&str> = self.text.split('\n').collect();
        let same = |(old, new): &(&&str, &Arc<Line>)| **old == new.text();
        let start = old.iter().zip(lines).take_while(same).count();
        let most = old.len().min(lines.len()) - start;
        let ends = old.iter().rev().zip(lines.iter().rev());
        let end = ends.take_while(same).count().min(most);
        let first_end = lines.len() - end;
        let written = lines.iter().enumerate().map(|(at, line)| Written {
            text: line.text().to_owned(),
            source: if at < start || old.len() == lines.len() {
                Some(at)
            } else {
                (at >= first_end).then(|| at + old.len() - lines.len())
            },
        });
        written.collect()
    }
}

/// Une ligne à écrire. `source` : la ligne d'origine dont elle garde la fin.
struct Written {
    text: String,
    source: Option<usize>,
}
