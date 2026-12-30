//! Les règles de l'outil, sans affichage (RG-19).

pub mod copied_text;
pub mod editing;
pub mod history;
pub mod keeping;
mod letters;
pub mod line;
pub mod line_kind;
pub mod markdown;
pub mod note_files;
pub mod note_format;
pub mod note_index;
pub mod note_list;
pub mod note_text;
pub mod outline;
pub mod settings;
pub mod shortcuts;
pub mod style;
pub mod task_list;
pub mod trash;
pub mod visible_lines;

#[cfg(test)]
pub mod random_test;
#[cfg(test)]
pub mod written_test;
