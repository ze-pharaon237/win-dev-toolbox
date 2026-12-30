//! Le contenu d'un fichier exporté (F-74, RG-366, RG-367, RG-428, RG-429). Sans egui (RG-19).

use std::sync::Arc;

use serde::Serialize;

use super::{
    copied_text,
    line::{Address, Line},
    line_kind::LineKind,
    note_text::Lines,
    outline,
    style::{Highlight, Size, Style, TextColor},
};

mod markdown_file;

pub use markdown_file::marked_line;

#[cfg(test)]
#[path = "export_test.rs"]
mod export_test;

const JSON_FORMAT: &str = "ngblays-note-export";
const JSON_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExportFormat {
    #[default]
    Markdown,
    Text,
    Json,
}

impl ExportFormat {
    pub const ALL: [Self; 3] = [Self::Markdown, Self::Text, Self::Json];

    pub fn extension(self) -> &'static str {
        match self {
            Self::Markdown => "md",
            Self::Text => "txt",
            Self::Json => "json",
        }
    }
}

/// `name` : le nom de la note. `lines` : toute la note, ou la sélection.
pub fn write(name: &str, lines: &Lines, format: ExportFormat) -> String {
    let lines = settled(lines);
    let mut text = match format {
        ExportFormat::Markdown => markdown_file::write(&lines),
        ExportFormat::Text => copied_text::texts(&lines).join("\n"),
        ExportFormat::Json => json(name, &lines),
    };
    text.push('\n');
    text
}

/// Une sélection peut commencer au milieu d'un accordéon : elle remonte au premier niveau.
fn settled(lines: &Lines) -> Lines {
    let highest = lines.iter().map(|line| line.level()).min();
    let mut lines = outline::shifted(lines, -i16::from(highest.unwrap_or_default()));
    outline::settle(None, &mut lines);
    lines
}

#[derive(Serialize)]
struct NoteFile<'a> {
    format: &'static str,
    version: u32,
    name: &'a str,
    lines: Vec<LineEntry<'a>>,
}

#[derive(Serialize)]
struct LineEntry<'a> {
    #[serde(flatten)]
    kind: KindEntry<'a>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parts: Option<Vec<PartEntry<'a>>>,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum KindEntry<'a> {
    Text {
        level: u8,
    },
    Accordion {
        level: u8,
        open: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        date: Option<String>,
    },
    Task {
        level: u8,
        done: bool,
    },
    Bullet {
        level: u8,
    },
    Quote {
        level: u8,
    },
    /// Tout le bloc.
    Code {
        level: u8,
        #[serde(skip_serializing_if = "Option::is_none")]
        language: Option<&'a str>,
        code: String,
    },
}

#[derive(Serialize)]
#[expect(clippy::struct_excessive_bools, reason = "une clé par mise en forme")]
struct PartEntry<'a> {
    text: &'a str,
    #[serde(skip_serializing_if = "is_false")]
    bold: bool,
    #[serde(skip_serializing_if = "is_false")]
    italic: bool,
    #[serde(skip_serializing_if = "is_false")]
    underline: bool,
    #[serde(skip_serializing_if = "is_false")]
    strike: bool,
    #[serde(skip_serializing_if = "is_false")]
    code: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<TextColor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    highlight: Option<Highlight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    size: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    link: Option<&'a str>,
}

/// La forme demandée par serde.
#[expect(clippy::trivially_copy_pass_by_ref, reason = "imposé par serde")]
fn is_false(value: &bool) -> bool {
    !value
}

fn json(name: &str, lines: &[Arc<Line>]) -> String {
    let mut entries = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let line = &lines[at];
        let level = line.level();
        let end = if line.kind().is_code() {
            outline::block_end(lines, at)
        } else {
            at + 1
        };
        let kind = match line.kind() {
            LineKind::Text => KindEntry::Text { level },
            LineKind::Accordion(accordion) => KindEntry::Accordion {
                level,
                open: accordion.is_open,
                date: accordion.date.map(|date| date.to_string()),
            },
            LineKind::Task { is_done } => KindEntry::Task {
                level,
                done: *is_done,
            },
            LineKind::Bullet => KindEntry::Bullet { level },
            LineKind::Quote => KindEntry::Quote { level },
            LineKind::Code(code) => KindEntry::Code {
                level,
                language: code.language.as_deref(),
                code: copied_text::texts(&lines[at..end]).join("\n"),
            },
        };
        let parts = (!line.kind().is_code()).then(|| {
            let parts = line.parts();
            let parts = parts.map(|part| entry(&line.text()[part.range], part.style, part.link));
            parts.collect()
        });
        entries.push(LineEntry { kind, parts });
        at = end;
    }
    let file = NoteFile {
        format: JSON_FORMAT,
        version: JSON_VERSION,
        name,
        lines: entries,
    };
    // Que des textes et des nombres : serde ne peut pas échouer ici.
    serde_json::to_string_pretty(&file).unwrap_or_default()
}

fn entry<'a>(text: &'a str, style: Style, link: Option<&'a Address>) -> PartEntry<'a> {
    PartEntry {
        text,
        bold: style.bold,
        italic: style.italic,
        underline: style.underline,
        strike: style.strike,
        code: style.code,
        color: style.color,
        highlight: style.highlight,
        size: match style.size {
            Size::Normal => None,
            Size::Small => Some("small"),
            Size::Large => Some("large"),
            Size::Title => Some("title"),
        },
        link: link.map(|link| &**link),
    }
}
