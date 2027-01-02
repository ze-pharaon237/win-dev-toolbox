//! Choisir un fichier ou un dossier, puis cocher ce qui sera scanné (F-51, RG-242 à RG-248, RG-302).

use std::{
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    thread,
    time::Duration,
};

use eframe::egui::{
    Align, Button, Frame, Label, Layout, Margin, Rect, RichText, ScrollArea, TextWrapMode, Ui,
    UiBuilder, pos2, vec2,
};
use egui_phosphor::regular as icons;

use crate::ui::components::buttons::checkbox;
use crate::{
    core::worker::Outcome,
    tools::trivy::{
        Refusal, Search, SearchAnswer, TrivyTool, Wanted,
        domain::files::{accepted_file::FileKind, folder_search::Found, project_name, tag},
        texts::Texts,
        ui::actions::{Action, Planned},
    },
    ui::{components::messages::message, style},
};

const PADDING: Margin = Margin::symmetric(16, 12);
/// Au-delà, la liste défile.
const MAX_HEIGHT: f32 = 200.0;
const LINE_HEIGHT: f32 = 24.0;
/// La part de la largeur qui revient au chemin. Le reste est pour le projet.
const PATH_SHARE: f32 = 0.55;
/// Entre deux affichages du dossier en cours.
const REFRESH: Duration = Duration::from_millis(200);

/// Ce qui a été trouvé, et ce que j'en garde (RG-246).
pub struct FilesToScan {
    files: Vec<FileToScan>,
    unreadable: usize,
}

struct FileToScan {
    file: PathBuf,
    kind: FileKind,
    /// Depuis le dossier choisi.
    shown_path: String,
    /// RG-248
    project: String,
    is_checked: bool,
}

impl FilesToScan {
    fn new(chosen: &Path, found: Found) -> Self {
        let files = found.files.into_iter().map(|(file, kind)| {
            let inside = file.strip_prefix(chosen).ok();
            // Choisi seul, le fichier n'a pas de chemin depuis lui-même.
            let inside = inside.filter(|path| !path.as_os_str().is_empty());
            let shown = inside.or(file.file_name().map(Path::new)).unwrap_or(&file);
            FileToScan {
                shown_path: shown.display().to_string(),
                project: project_name::name_of(project_name::module_of(&file, kind)),
                is_checked: true,
                file,
                kind,
            }
        });
        Self {
            files: files.collect(),
            unreadable: found.unreadable,
        }
    }

    fn checked(&self) -> usize {
        self.files.iter().filter(|file| file.is_checked).count()
    }
}

impl TrivyTool {
    /// RG-07 : la fenêtre de Windows attend mon choix dans son propre thread.
    pub(in crate::tools::trivy::ui) fn open_dialog(
        &mut self,
        ui: &Ui,
        texts: &Texts,
        is_folder: bool,
    ) {
        let wanted = if is_folder {
            let scans = self.scans.as_ref();
            Wanted::Folder(scans.and_then(|scans| scans.list().last_folder.clone()))
        } else {
            Wanted::File(texts.file_filter.clone())
        };
        let (sender, receiver) = mpsc::channel();
        self.picking = Some(receiver);
        let pick = Arc::clone(&self.pick);
        let ctx = ui.ctx().clone();
        thread::spawn(move || {
            // Si l'appli s'est fermée entre-temps, personne n'attend plus la réponse.
            let _ = sender.send(pick(&wanted));
            ctx.request_repaint();
        });
    }

    pub(in crate::tools::trivy) fn follow_choice(&mut self, ui: &Ui) {
        let Some(picking) = &self.picking else { return };
        match picking.try_recv() {
            Err(mpsc::TryRecvError::Empty) => {}
            Ok(Some(chosen)) => {
                self.picking = None;
                self.look_at(ui, chosen);
            }
            Ok(None) | Err(mpsc::TryRecvError::Disconnected) => self.picking = None,
        }
    }

    /// RG-245 : un nouveau choix remplace le parcours précédent.
    pub(in crate::tools::trivy::ui) fn look_at(&mut self, ui: &Ui, chosen: PathBuf) {
        // RG-295 : la page dit déjà pourquoi, sans attendre un fichier.
        if self.is_on_network {
            return;
        }
        self.refusal = None;
        if self.is_busy() {
            self.refusal = Some(match self.downloading {
                Some(_) => Refusal::BusyWithBase,
                None => Refusal::Busy,
            });
            return;
        }
        if self.scans.is_none() {
            // RG-41
            self.refusal = Some(Refusal::FolderReadOnly);
            return;
        }
        self.choice = None;
        self.opened = None;
        let search = || Search {
            chosen: chosen.clone(),
            current: Arc::default(),
        };
        let followed = search();
        let asked = Search {
            current: Arc::clone(&followed.current),
            ..search()
        };
        self.searching = Some(followed);
        let ctx = ui.ctx().clone();
        self.searcher.submit(asked, move || ctx.request_repaint());
    }

    pub(in crate::tools::trivy) fn follow_search(&mut self, ui: &Ui) {
        let Some((end, _)) = self.searcher.poll() else {
            if self.searching.is_some() {
                ui.ctx().request_repaint_after(REFRESH);
            }
            return;
        };
        let Some(Search { chosen, .. }) = self.searching.take() else {
            return;
        };
        match end {
            Outcome::Done(SearchAnswer::Files(found)) => {
                self.remember_folder(&chosen, &found);
                if found.files.is_empty() {
                    self.refusal = Some(Refusal::NothingFound);
                }
                if !found.files.is_empty() || found.unreadable > 0 {
                    self.choice = Some(FilesToScan::new(&chosen, found));
                }
            }
            Outcome::Done(SearchAnswer::OwnFile) => self.refusal = Some(Refusal::OwnFile),
            Outcome::Done(SearchAnswer::NotAccepted) => self.refusal = Some(Refusal::NotAccepted),
            Outcome::Done(SearchAnswer::Unreachable) | Outcome::Crashed => {
                self.refusal = Some(Refusal::Unreachable(chosen));
            }
        }
    }

    /// RG-277 : le prochain choix s'ouvrira là.
    fn remember_folder(&self, chosen: &Path, found: &Found) {
        let is_file = found.files.iter().any(|(file, _)| file == chosen);
        // Un chemin qui n'est pas du texte ne pourrait pas être gardé.
        if is_file || chosen.to_str().is_none() {
            return;
        }
        if let Some(scans) = &self.scans {
            scans.list().last_folder = Some(chosen.to_owned());
            self.save_soon();
        }
    }

    /// RG-247 : le même tag pour tous les fichiers cochés.
    pub(in crate::tools::trivy::ui) fn scan_choice(&mut self, ui: &Ui) {
        let Some(tag) = tag::parse(&self.tag).map(str::to_owned) else {
            return;
        };
        let Some(choice) = self.choice.take() else {
            return;
        };
        // RG-663 : sinon, elle cacherait peut-être ces fichiers.
        self.list_search.clear();
        let files = choice.files.into_iter().filter(|file| file.is_checked);
        let files = files.map(|file| Planned {
            file: file.file,
            kind: file.kind,
            tag: tag.clone(),
            is_kept: false,
        });
        self.plan(ui, files.collect());
    }

    /// RG-245
    pub(in crate::tools::trivy::ui) fn show_search(
        &self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let Some(search) = &self.searching else {
            return;
        };
        card(ui).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.weak(icons::FOLDER_OPEN);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(&texts.common().cancel).clicked() {
                        actions.push(Action::CancelSearch);
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let folder = search.current.get().display().to_string();
                        let text = texts.searching.replace("{folder}", &folder);
                        ui.add(Label::new(text).truncate());
                    });
                });
            });
        });
    }

    pub(in crate::tools::trivy::ui) fn show_files_to_scan(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let can_scan = !self.is_busy() && self.question.is_none() && self.cleaning.is_none();
        let tag = tag::parse(&self.tag);
        let Some(choice) = &mut self.choice else {
            return;
        };
        card(ui).show(ui, |ui| {
            let checked = choice.checked();
            ui.horizontal(|ui| {
                let mut are_all_checked = checked == choice.files.len() && checked > 0;
                let select_all = ui.add_enabled_ui(!choice.files.is_empty(), |ui| {
                    checkbox::show(ui, &mut are_all_checked, &texts.fields().select_all)
                });
                if select_all.inner.changed() {
                    for file in &mut choice.files {
                        file.is_checked = are_all_checked;
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let visuals = &ui.visuals().selection;
                    let text = RichText::new(texts.scan(checked)).color(visuals.stroke.color);
                    let button = Button::new(text).fill(visuals.bg_fill);
                    let can_scan = can_scan && checked > 0 && tag.is_some();
                    if ui.add_enabled(can_scan, button).clicked() {
                        actions.push(Action::ScanChoice);
                    }
                    if ui.button(&texts.common().close).clicked() {
                        actions.push(Action::CloseChoice);
                    }
                });
            });
            let tag = tag.unwrap_or(&self.tag);
            let area = ScrollArea::vertical()
                .id_salt("files_to_scan")
                .max_height(MAX_HEIGHT);
            // Seules les lignes visibles sont dessinées.
            area.show_rows(ui, LINE_HEIGHT, choice.files.len(), |ui, rows| {
                for file in &mut choice.files[rows] {
                    show_file(ui, file, tag);
                }
            });
            if choice.unreadable > 0 {
                message::warning(ui, &texts.unreadable_folders(choice.unreadable));
            }
        });
    }
}

/// Deux colonnes : un long chemin ne cache jamais le nom du projet.
fn show_file(ui: &mut Ui, file: &mut FileToScan, tag: &str) {
    let (line, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), LINE_HEIGHT),
        eframe::egui::Sense::hover(),
    );
    let middle = line.left() + line.width() * PATH_SHARE;
    let gap = ui.spacing().item_spacing.x;
    let layout = Layout::left_to_right(Align::Center);
    let path = Rect::from_min_max(line.min, pos2(middle - gap, line.bottom()));
    // « new_child » ne déplace pas la suite de la page, déjà placée sous la ligne.
    let mut left = ui.new_child(UiBuilder::new().max_rect(path).layout(layout));
    left.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
    checkbox::show(&mut left, &mut file.is_checked, &file.shown_path)
        .on_hover_text(file.file.display().to_string());
    let project = Rect::from_min_max(pos2(middle, line.top()), line.max);
    let text = format!("{} {}:{tag}", icons::ARROW_RIGHT, file.project);
    ui.new_child(UiBuilder::new().max_rect(project).layout(layout))
        .add(Label::new(RichText::new(text).weak()).truncate());
}

pub fn card(ui: &Ui) -> Frame {
    Frame::new()
        .fill(ui.visuals().window_fill)
        .stroke(ui.visuals().window_stroke)
        .corner_radius(style::CARD_RADIUS)
        .inner_margin(PADDING)
}
