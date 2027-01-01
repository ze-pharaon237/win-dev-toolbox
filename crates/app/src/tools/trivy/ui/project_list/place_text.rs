//! « dossier / module / fichier » dans la liste (RG-552, RG-562), avec ce qui est cherché (RG-659).

use std::{ops::Range, slice};

use eframe::egui::{FontId, TextStyle, Ui, text::LayoutJob};

use super::found_text;
use crate::{
    tools::trivy::domain::scan_list::{Entry, Level, Project, list_search::ListSearch},
    ui::{style, theme::Color},
};

/// L'espace entre deux dossiers, et avant le fichier (RG-552).
const SLASH: &str = " / ";

/// Ce qui est écrit, morceau par morceau, et où en est la lecture du chemin affiché.
struct Writing<'a> {
    ui: &'a Ui,
    job: LayoutJob,
    /// Cherché dans tout le chemin, avec un seul caractère entre deux dossiers.
    found: Vec<Range<usize>>,
    at: usize,
}

impl<'a> Writing<'a> {
    /// `hidden` : le début du chemin, déjà écrit ailleurs ou trop long.
    fn new(ui: &'a Ui, search: Option<&ListSearch>, path: &str, hidden: usize) -> Self {
        let found = search.map(|search| search.found_in(path));
        Self {
            ui,
            job: LayoutJob::default(),
            found: found.unwrap_or_default(),
            at: hidden,
        }
    }

    fn add(&mut self, text: &str, look: (FontId, Color)) {
        let place = (self.at, &*self.found);
        found_text::append(self.ui, &mut self.job, text, look, place);
        self.at += text.chars().count();
    }

    fn add_slash(&mut self, look: (FontId, Color)) {
        let is_found = self.found.iter().any(|range| range.contains(&self.at));
        // Trois caractères à l'écran, pour un seul dans le chemin.
        let whole = 0..SLASH.len();
        let found = if is_found {
            slice::from_ref(&whole)
        } else {
            &[]
        };
        found_text::append(self.ui, &mut self.job, SLASH, look, (0, found));
        self.at += 1;
    }

    fn add_folders(&mut self, folders: &[String], look: &(FontId, Color)) {
        for (index, folder) in folders.iter().enumerate() {
            if index > 0 {
                self.add_slash(look.clone());
            }
            self.add(folder, look.clone());
        }
    }
}

/// La place, en caractères, de ce qui finit le chemin.
fn start_of(path: &str, end: &str) -> usize {
    path.chars().count() - end.chars().count()
}

/// Le nom d'un titre.
pub fn folders(
    ui: &Ui,
    search: Option<&ListSearch>,
    project: &Project<'_>,
    look: (FontId, Color),
) -> LayoutJob {
    let path = project.shown_path(None);
    let start = start_of(&path, &project.folders.join("/"));
    let mut writing = Writing::new(ui, search, &path, start);
    writing.add_folders(&project.folders, &look);
    writing.job
}

/// Une ligne qui nomme aussi ses dossiers, à partir de `first` : le premier est caché si la place manque.
pub fn whole(
    ui: &Ui,
    search: Option<&ListSearch>,
    project: &Project<'_>,
    entry: &Entry,
    first: usize,
) -> LayoutJob {
    let font = TextStyle::Body.resolve(ui.style());
    // RG-664 : dans un groupe, seul le titre est en gras.
    let folder_font = if project.level == Level::Card {
        FontId::new(font.size, style::bold())
    } else {
        font.clone()
    };
    let visuals = ui.visuals();
    let folders = &project.folders[first.min(project.folders.len())..];
    let path = project.shown_path(Some(entry));
    let file = entry.file_name();
    let mut shown = folders.join("/");
    if !folders.is_empty() {
        shown.push('/');
    }
    let start = start_of(&path, &(shown + &file));
    let mut writing = Writing::new(ui, search, &path, start);
    writing.add_folders(folders, &(folder_font, visuals.text_color()));
    if !folders.is_empty() {
        writing.add_slash((font.clone(), visuals.weak_text_color()));
    }
    writing.add(&file, (font, visuals.hyperlink_color));
    writing.job
}
