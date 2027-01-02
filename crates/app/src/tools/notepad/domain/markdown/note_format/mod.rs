//! Le fichier d'une note : du Markdown et quelques balises (RG-359, RG-377, RG-381). Sans egui (RG-19).
//! La lecture est dans `reader.rs`, l'écriture dans `writer.rs`, et seulement là. Leurs marques sont ici.
//!
//! Ce qui est placé sous une tâche ou une puce a deux espaces de retrait par niveau. Ce qui est dans un
//! accordéon est entre `<details>` et `</details>`, et son retrait repart de zéro.

use std::{str, sync::Arc};

use super::source::{Problem, Source, SourceFormat};
use crate::tools::notepad::domain::{notes::protection::Protection, text::note_text::Lines};
use {
    reader::{Reader, lines_of, read_body, read_header},
    writer::write_lines,
};

pub use {
    encrypted::read_clear,
    writer::{fence_of, write_clear},
};

mod encrypted;
mod reader;
mod tags;
mod writer;

#[cfg(test)]
#[path = "note_format_test.rs"]
mod note_format_test;

const HEADER: &str = "ngblays-note: ";
/// RG-381 : la version 1 n'avait pas de citation, et « > » y était un texte (RG-438). La version 2 n'avait
/// que deux titres (RG-521). Une note chiffrée a la sienne, la 4 (ADR 0053). Avant la version 5, le titre d'un
/// accordéon du jour n'avait pas sa taille : il était seulement affiché en H3 (RG-684).
const VERSION: u32 = 5;
const FIRST_WITH_DAY_SIZES: u32 = 5;
const FIRST_WITH_QUOTES: u32 = 2;
const NAME: &str = "name: ";
/// RG-469 : seulement quand le texte qui suit est à garder tel quel.
const SOURCE: &str = "source: ";
/// RG-522 : le mode de chiffrement.
const ENCRYPTED: &str = "encrypted: ";
const HEADER_END: &str = "---";
/// Bien plus que la version et le nom.
pub const LONGEST_HEADER: usize = 4096;
/// Les balises des accordéons.
const LINE_TAGS: [&str; 4] = [DETAILS, DETAILS_END, SUMMARY, SUMMARY_END];
const DETAILS: &str = "<details";
const DETAILS_END: &str = "</details>";
const SUMMARY: &str = "<summary>";
const SUMMARY_END: &str = "</summary>";
const OPEN: &str = "open";
const DATE: &str = "date=";
const DATE_FORMAT: &str = "%Y-%m-%d";
const TASK: &str = "- [ ] ";
const DONE_TASK: &str = "- [x] ";
const BULLET: &str = "- ";
const QUOTE: &str = "> ";
const TAB: &str = "tab=";
/// RG-673
const HEIGHT: &str = "lines=";
/// RG-676
const REDUCES: &str = "reduce=yes";
const INDENT: &str = "  ";
/// Entoure un bloc de code. Plus long si le code en contient déjà un.
const SHORTEST_FENCE: usize = 3;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Note {
    pub name: String,
    pub lines: Lines,
    /// RG-468, RG-469 : ce qui est écrit dans le source, à garder tel quel. Il passe avant `lines`.
    pub source: Option<Source>,
    /// RG-464 : le texte d'où viennent les lignes d'un `.md`, s'il a changé dans le source.
    pub file_text: Option<Arc<str>>,
    /// RG-522
    pub protection: Protection,
}

/// Pourquoi un fichier n'est pas lu. RG-15 : son contenu n'est pas cité.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatError {
    NotANote,
    /// Écrit par une version plus récente de l'appli.
    Newer,
    /// RG-533 : chiffré par un autre compte ou un autre PC, ou abîmé.
    Undecipherable,
}

/// Le contenu du fichier. RG-525 : `None` si Windows refuse de chiffrer.
pub fn write(note: &Note) -> Option<String> {
    let clear = write_clear(note);
    if note.protection.is_encrypted() {
        encrypted::write(note, clear)
    } else {
        Some(clear)
    }
}

/// RG-464 : le source de ces lignes, sans l'en-tête du fichier.
pub fn write_source(lines: &Lines) -> String {
    let mut out = String::new();
    write_lines(&mut out, lines);
    // Celui de la dernière ligne.
    out.pop();
    out
}

/// RG-465 : les lignes d'un source, et sa première erreur.
pub fn read_source<'a>(source: impl Iterator<Item = &'a str>) -> (Lines, Option<Problem>) {
    Reader::read(source, true)
}

/// RG-783 : un texte collé, s'il est écrit comme une note : avec son en-tête, ou un accordéon. Rien sinon. La
/// ligne d'une erreur compte depuis le début du texte.
pub fn read_pasted(text: &str) -> Option<Result<Lines, Problem>> {
    reader::read_pasted(text)
}

/// RG-781, RG-782 : une note préparée ailleurs. Mal écrite, elle garde son source tel quel. Sans en-tête, tout
/// est son texte.
pub fn read_import(bytes: &[u8]) -> Result<Note, FormatError> {
    let text = str::from_utf8(bytes).map_err(|_| FormatError::NotANote)?;
    if text.contains('\0') {
        return Err(FormatError::NotANote);
    }
    let mut lines = lines_of(text);
    let mut note = match read_header(&mut lines) {
        Err(FormatError::NotANote) => {
            lines = lines_of(text);
            Note::default()
        }
        Err(problem) => return Err(problem),
        Ok(_) => read(bytes)?,
    };
    if note.protection.is_encrypted() || note.source.is_some() {
        return Ok(note);
    }
    let source = Source::new(SourceFormat::Note, lines);
    let (read, problem) = source.read();
    if note.lines.is_empty() {
        note.lines = read;
    }
    note.source = problem.map(|_| source);
    Ok(note)
}

/// Le nom d'une note et son chiffrement, sans lire son texte. `start` : le début du fichier, au moins `LONGEST_HEADER` octets
/// s'il en a autant.
pub fn read_name(start: &[u8]) -> Result<(String, Protection), FormatError> {
    let text = match str::from_utf8(start) {
        Ok(text) => text,
        // Le dernier caractère est peut-être coupé.
        Err(error) => str::from_utf8(&start[..error.valid_up_to()]).unwrap_or_default(),
    };
    read_header(&mut lines_of(text)).map(|header| (header.name, header.protection))
}

pub fn read(bytes: &[u8]) -> Result<Note, FormatError> {
    let text = str::from_utf8(bytes).map_err(|_| FormatError::NotANote)?;
    let mut lines = lines_of(text);
    let header = read_header(&mut lines)?;
    if header.protection.is_encrypted() {
        return encrypted::read(header, lines);
    }
    Ok(read_body(header, lines))
}

/// Le niveau qui n'a pas de retrait.
fn base(open: &[u8]) -> u8 {
    open.last().map_or(0, |level| level + 1)
}

fn is_escapable(letter: char) -> bool {
    letter.is_ascii_punctuation() || letter == ' '
}
