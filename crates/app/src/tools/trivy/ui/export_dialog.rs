//! L'export CSV : les colonnes et le séparateur, puis l'emplacement (F-56, RG-274 à RG-276, RG-308,
//! RG-315).

use std::{
    ffi::OsString,
    io,
    path::Path,
    process,
    sync::{Arc, mpsc},
    thread,
};

use eframe::egui::{Grid, Ui};

use super::questions::Question;
use crate::{
    system::safe_file,
    tools::trivy::{
        TrivyTool, Wanted,
        domain::{
            csv_export::{self, Column, Names, Separator},
            report::Report,
            version::Ecosystem,
        },
        texts::Texts,
    },
    ui::components::{dialog, message},
};

const COLUMNS_PER_ROW: usize = 3;
const LINE_HEIGHT: f32 = 24.0;

/// Ce que je vois au moment du clic : un nouveau scan ne le change plus.
#[derive(Clone, Debug)]
pub struct Export {
    pub report: Arc<Report>,
    /// Les vulnérabilités visibles, dans l'ordre affiché.
    pub shown: Vec<usize>,
    pub ecosystem: Ecosystem,
    /// Sans l'extension.
    pub name: String,
    pub columns: Vec<Column>,
    pub separator: Separator,
}

/// Comment un export s'est terminé.
pub enum Exported {
    /// Avec le nom du fichier écrit.
    Done(String),
    Failed,
}

impl Export {
    fn text(&self, texts: &Texts) -> String {
        let shown = self.shown.iter();
        let found = shown.filter_map(|&place| self.report.vulnerabilities.get(place));
        let names = Names {
            column: &|column| texts.column(column),
            severity: &|severity| texts.severity_name(severity),
        };
        csv_export::write(found, self.ecosystem, &self.columns, self.separator, &names)
    }
}

impl TrivyTool {
    pub(super) fn ask_to_export(&mut self, ui: &Ui, texts: &Texts, mut export: Export) {
        let buttons = [(true, &*texts.export), (false, &*texts.cancel)];
        let answer = dialog::show(ui.ctx(), &texts.export_title, buttons, false, |ui| {
            show_choices(ui, texts, &mut export);
        });
        match answer {
            Some(false) => {}
            Some(true) if !export.columns.is_empty() => {
                self.settings.export_columns.clone_from(&export.columns);
                self.settings.export_separator = export.separator;
                self.export(ui, texts, export);
            }
            _ => self.question = Some(Question::Export(export)),
        }
    }

    /// RG-07 : la fenêtre de Windows attend mon choix dans son propre thread, qui écrit ensuite.
    fn export(&mut self, ui: &Ui, texts: &Texts, export: Export) {
        self.exported = None;
        let wanted = Wanted::NewFile {
            filter: texts.csv_filter.clone(),
            proposed: format!("{}.csv", export.name),
        };
        let (sender, receiver) = mpsc::channel();
        self.exporting = Some(receiver);
        let pick = Arc::clone(&self.pick);
        let ctx = ui.ctx().clone();
        let texts = Texts::of(texts.language);
        thread::spawn(move || {
            let file = pick(&wanted);
            let end = file.map(|file| {
                let name = file.file_name().unwrap_or_default().to_string_lossy();
                match write(&file, export.text(texts).as_bytes()) {
                    Ok(()) => Exported::Done(name.into_owned()),
                    Err(_) => Exported::Failed,
                }
            });
            // Si l'appli s'est fermée entre-temps, personne n'attend plus la réponse.
            let _ = sender.send(end);
            ctx.request_repaint();
        });
    }

    pub(in crate::tools::trivy) fn follow_export(&mut self) {
        let Some(exporting) = &self.exporting else {
            return;
        };
        let end = match exporting.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => Some(Exported::Failed),
            Ok(end) => end,
        };
        self.exporting = None;
        self.exported = end;
    }
}

fn show_choices(ui: &mut Ui, texts: &Texts, export: &mut Export) {
    ui.weak(texts.exported_count(export.shown.len()));
    ui.spacing_mut().interact_size.y = LINE_HEIGHT;
    ui.spacing_mut().item_spacing.y = 2.0;
    Grid::new("export_columns").show(ui, |ui| {
        for (index, column) in Column::ALL.into_iter().enumerate() {
            let mut is_checked = export.columns.contains(&column);
            if ui.checkbox(&mut is_checked, texts.column(column)).changed() {
                if is_checked {
                    export.columns.push(column);
                } else {
                    export.columns.retain(|known| *known != column);
                }
            }
            if (index + 1).is_multiple_of(COLUMNS_PER_ROW) {
                ui.end_row();
            }
        }
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(&texts.separator);
        for (separator, name) in [
            (Separator::Semicolon, &texts.semicolon),
            (Separator::Comma, &texts.comma),
        ] {
            ui.radio_value(&mut export.separator, separator, name);
        }
    });
    ui.weak(&texts.separator_help);
    if export.columns.is_empty() {
        message::warning(ui, &texts.no_column);
    }
}

/// RG-276 : écrit à côté, puis renommé. Après un échec, il ne reste rien, et un ancien fichier du même
/// nom est toujours entier.
fn write(file: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut temporary = file.file_name().map_or(OsString::new(), OsString::from);
    temporary.push(format!(".{}.tmp", process::id()));
    safe_file::replace(&file.with_file_name(temporary), file, bytes)
}

/// Le nom proposé. Un dossier de WSL peut contenir des caractères que Windows refuse.
pub fn file_name(project_and_tag: &str, file: &str) -> String {
    let name = format!("{project_and_tag}-{file}");
    name.replace(
        |letter: char| letter.is_control() || r#"<>:"/\|?*"#.contains(letter),
        "-",
    )
}
