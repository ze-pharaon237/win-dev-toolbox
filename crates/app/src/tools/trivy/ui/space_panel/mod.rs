//! L'espace occupé par Trivy : toujours visible, et expliqué en cliquant (RG-286, RG-287, RG-293).
//! La liste des fichiers gardés est dans `kept_files_list.rs`.

use std::{io, mem, sync::mpsc};

use chrono::Utc;
use eframe::egui::{
    Align, Button, Context, Id, Label, Layout, Popup, PopupCloseBehavior, RichText, ScrollArea, Ui,
    WidgetInfo, accesskit::Role,
};
use egui_phosphor::regular as icons;

use super::{
    actions::{Action, Location},
    questions::{Question, Removal},
};
use crate::ui::components::buttons::text_button;
use crate::{
    tools::trivy::{
        TrivyTool,
        domain::{
            bases::{self, Base, Installed},
            scan_list::Entry,
        },
        texts::Texts,
    },
    ui::{components::messages::message, style},
};

pub mod kept_files_list;

const WIDTH: f32 = 620.0;
/// Entre la fenêtre et le contenu du panneau : à la taille minimale, il défile (RG-04).
const HEIGHT_MARGIN: f32 = 140.0;

/// Mesuré quand il change, pas à chaque image.
#[derive(Default)]
pub struct Space {
    installed: [Option<Installed>; Base::ALL.len()],
    free: Option<u64>,
    pub is_not_opened: bool,
    is_not_removed: bool,
    /// RG-292 : à ouvrir au prochain affichage de l'outil.
    pub is_to_open: bool,
    /// RG-294 : fermées au départ.
    pub shows_copies: bool,
    pub shows_results: bool,
}

impl Space {
    pub fn base(&self, base: Base) -> Option<Installed> {
        self.installed[base as usize]
    }

    fn bases(&self) -> u64 {
        self.installed.iter().flatten().map(|base| base.bytes).sum()
    }
}

pub fn id() -> Id {
    Id::unique("trivy_space")
}

impl TrivyTool {
    pub(in crate::tools::trivy) fn measure_space(&mut self) {
        let Some(folders) = &self.folders else { return };
        self.space.installed = Base::ALL.map(|base| bases::read(folders, base));
        self.space.free = (self.free_space)(&folders.cache);
    }

    /// RG-287 : une base de 2 Go s'efface hors du fil de l'interface.
    pub(super) fn clean(&mut self, ui: &Ui, base: Base) {
        let Some(folders) = self.folders.clone() else {
            return;
        };
        self.clean_with(ui.ctx(), move || bases::remove(&folders, base));
    }

    /// Une suppression après l'autre, dans le thread de l'outil. Les tailles sont mesurées ensuite.
    pub(super) fn clean_with(
        &mut self,
        ctx: &Context,
        work: impl FnOnce() -> io::Result<()> + Send + 'static,
    ) {
        let (sender, receiver) = mpsc::channel();
        self.cleaning = Some(receiver);
        self.space.is_not_removed = false;
        let ctx = ctx.clone();
        self.worker.queue(move || {
            let _ = sender.send(work());
            ctx.request_repaint();
        });
    }

    /// RG-268, RG-287, RG-294 : la liste change tout de suite, les fichiers sont supprimés ensuite.
    pub(super) fn remove(&mut self, ui: &Ui, removal: &Removal) {
        let Some(scans) = self.scans.clone() else {
            return;
        };
        {
            let mut list = scans.list();
            match removal {
                Removal::Lines(ids) => list.remove(ids),
                Removal::Copies(ids) => {
                    for id in ids {
                        if let Some(entry) = list.get_mut(*id) {
                            entry.copy = None;
                        }
                    }
                }
            }
        }
        self.clean_with(ui.ctx(), move || scans.save_and_clean());
    }

    pub(in crate::tools::trivy) fn follow_cleaning(&mut self) {
        let Some(cleaning) = &self.cleaning else {
            return;
        };
        let result: io::Result<()> = match cleaning.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Ok(result) => result,
            Err(mpsc::TryRecvError::Disconnected) => Err(io::ErrorKind::Other.into()),
        };
        self.cleaning = None;
        self.space.is_not_removed = result.is_err();
        self.measure_space();
    }

    pub(super) fn show_space(&mut self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let total = self.total_space(texts);
        // RG-557 : la date n'est plus que dans le panneau. Le bouton dit s'il faut la regarder.
        let base = self.space.base(Base::Vulnerabilities);
        let is_fresh = base.is_some_and(|base| !base.is_outdated(Utc::now()));
        // RG-723 : seulement la taille. Le nom est au survol, et lu par un lecteur d'écran.
        let size = self.space_size(texts);
        let text = if is_fresh {
            RichText::new(format!(
                "{} {size} {}",
                icons::HARD_DRIVES,
                icons::CARET_DOWN
            ))
        } else {
            let text = format!("{} {size} {}", icons::WARNING, icons::CARET_DOWN);
            RichText::new(text).color(ui.visuals().warn_fg_color)
        };
        let button = ui.add(Button::new(text).frame_when_inactive(false));
        button.widget_info(|| WidgetInfo::labeled(Role::Button, true, &total));
        let button = button.on_hover_text(&total);
        if mem::take(&mut self.space.is_to_open) {
            Popup::open_id(ui.ctx(), id());
        }
        if button.clicked() {
            // La place libre a pu changer depuis la dernière fois.
            self.measure_space();
            self.space.is_not_opened = false;
        }
        Popup::from_toggle_button_response(&button)
            .id(id())
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_width(WIDTH);
                self.show_space_title(ui, texts);
                let height = ui.ctx().content_rect().height() - HEIGHT_MARGIN;
                let area = ScrollArea::vertical().max_height(height);
                area.show(ui, |ui| self.show_space_items(ui, texts, true, actions));
            });
    }

    fn total_space(&self, texts: &Texts) -> String {
        texts.space.replace("{size}", &self.space_size(texts))
    }

    fn space_size(&self, texts: &Texts) -> String {
        let kept: u64 = match &self.scans {
            Some(scans) => scans.list().entries().iter().map(Entry::bytes).sum(),
            None => 0,
        };
        texts.size(self.space.bases() + kept)
    }

    /// Le total, la place libre, et ce qui n'a pas marché. Aussi dans les réglages (RG-280).
    pub(super) fn show_space_title(&self, ui: &mut Ui, texts: &Texts) {
        let mut title = self.total_space(texts);
        if let Some(free) = self.space.free {
            let free = texts.free_space.replace("{size}", &texts.size(free));
            title += &format!(" · {free}");
        }
        ui.label(RichText::new(title).size(style::SECTION_TITLE_SIZE));
        if self.space.is_not_removed {
            message::error(ui, &texts.not_removed);
        }
        if self.space.is_not_opened {
            message::error(ui, &texts.folder_not_opened);
        }
    }

    /// RG-286 : poste par poste.
    pub(super) fn show_space_items(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        shows_dates: bool,
        actions: &mut Vec<Action>,
    ) {
        for base in Base::ALL {
            ui.separator();
            self.show_base(ui, texts, base, shows_dates, actions);
        }
        self.show_kept_files(ui, texts, actions);
    }

    /// `shows_dates` : sa date et « Mettre à jour ». Les réglages les montrent déjà ailleurs (RG-280).
    fn show_base(
        &self,
        ui: &mut Ui,
        texts: &Texts,
        base: Base,
        shows_dates: bool,
        actions: &mut Vec<Action>,
    ) {
        let (name, help) = texts.base(base);
        let installed = self.space.base(base);
        ui.push_id(name, |ui| {
            let size = installed.map(|installed| installed.bytes);
            let open = Action::OpenLocation(Location::Base(base));
            let clean = Action::Ask(Question::Clean(base));
            let show_name = |ui: &mut Ui| drop(ui.label(name));
            self.show_item(ui, texts, show_name, size, [open, clean], actions);
            if shows_dates {
                self.show_base_date(ui, texts, base, actions);
            }
            ui.add(Label::new(RichText::new(help).weak()).wrap());
        });
    }

    /// Un poste : son nom, sa taille, « Ouvrir l'emplacement » et « Nettoyer ». `size` est vide s'il est
    /// absent.
    pub(super) fn show_item(
        &self,
        ui: &mut Ui,
        texts: &Texts,
        show_name: impl FnOnce(&mut Ui),
        size: Option<u64>,
        [open, clean]: [Action; 2],
        actions: &mut Vec<Action>,
    ) {
        ui.horizontal(|ui| {
            show_name(ui);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let is_present = size.is_some();
                // RG-280 : jamais pendant un scan, qui s'en sert.
                let can_clean = is_present && self.can_change_list();
                if ui
                    .add_enabled(can_clean, text_button::removal(ui, &texts.clean_up))
                    .clicked()
                {
                    actions.push(clean);
                }
                // RG-293
                let text = format!("{} {}", icons::FOLDER_OPEN, texts.open_location);
                if ui.add_enabled(is_present, Button::new(text)).clicked() {
                    actions.push(open);
                }
                ui.label(match size {
                    Some(size) => texts.size(size),
                    None => texts.absent.clone(),
                });
            });
        });
    }
}
