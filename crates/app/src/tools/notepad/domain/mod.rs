//! Les règles de l'outil, sans affichage (RG-19).

pub mod code_colors;
pub mod code_indent;
pub mod copied_text;
pub mod editing;
pub mod export;
pub mod history;
mod json_layout;
pub mod keeping;
mod letters;
pub mod line;
pub mod line_kind;
pub mod links;
pub mod markdown;
pub mod markdown_reader;
pub mod note_files;
pub mod note_format;
pub mod note_index;
pub mod note_list;
pub mod note_text;
pub mod outline;
pub mod outside_file;
pub mod search;
pub mod settings;
pub mod shortcuts;
pub mod source;
pub mod style;
pub mod task_list;
pub mod trash;
pub mod visible_lines;

#[cfg(test)]
pub mod random_test;
#[cfg(test)]
pub mod written_test;
