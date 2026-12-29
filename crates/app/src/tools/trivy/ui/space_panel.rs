//! L'espace occupé par Trivy : toujours visible, et expliqué en cliquant (RG-286, RG-287, RG-293).

use std::{io, sync::mpsc};

use eframe::egui::{Align, Button, Id, Label, Layout, Popup, PopupCloseBehavior, RichText, Ui};
use egui_phosphor::regular as icons;

use super::actions::Action;
use crate::{
    tools::trivy::{
        TrivyTool,
        domain::bases::{self, Base, Installed},
        texts::Texts,
    },
    ui::{components::message, style},
};

const WIDTH: f32 = 620.0;

/// Mesuré quand il change, pas à chaque image.
#[derive(Default)]
pub struct Space {
    installed: [Option<Installed>; Base::ALL.len()],
    free: Option<u64>,
    pub is_not_opened: bool,
    is_not_removed: bool,
}

impl Space {
    pub fn base(&self, base: Base) -> Option<Installed> {
        self.installed[base as usize]
    }

    fn total(&self) -> u64 {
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
        let (sender, receiver) = mpsc::channel();
        self.cleaning = Some(receiver);
        self.space.is_not_removed = false;
        let ctx = ui.ctx().clone();
        self.worker.queue(move || {
            let _ = sender.send(bases::remove(&folders, base));
            ctx.request_repaint();
        });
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
        let total = texts
            .space
            .replace("{size}", &texts.size(self.space.total()));
        let button = ui.button(format!("{total} {}", icons::CARET_DOWN));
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
                let mut title = total;
                if let Some(free) = self.space.free {
                    let free = texts.free_space.replace("{size}", &texts.size(free));
                    title += &format!(" · {free}");
                }
                ui.label(RichText::new(title).size(style::SECTION_TITLE_SIZE));
                for base in Base::ALL {
                    ui.separator();
                    self.show_base(ui, texts, base, actions);
                }
                if self.space.is_not_removed {
                    message::error(ui, &texts.not_removed);
                }
                if self.space.is_not_opened {
                    message::error(ui, &texts.folder_not_opened);
                }
            });
    }

    fn show_base(&self, ui: &mut Ui, texts: &Texts, base: Base, actions: &mut Vec<Action>) {
        let (name, help) = texts.base(base);
        let installed = self.space.base(base);
        ui.push_id(name, |ui| {
            ui.horizontal(|ui| {
                ui.label(name);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let is_present = installed.is_some();
                    // RG-280 : jamais pendant un scan, qui s'en sert.
                    let can_clean = is_present && !self.is_scanning && self.cleaning.is_none();
                    if ui
                        .add_enabled(can_clean, Button::new(&texts.clean_up))
                        .clicked()
                    {
                        actions.push(Action::AskToClean(base));
                    }
                    // RG-293
                    let text = format!("{} {}", icons::FOLDER_OPEN, texts.open_location);
                    if ui.add_enabled(is_present, Button::new(text)).clicked() {
                        actions.push(Action::OpenLocation(base));
                    }
                    ui.label(match installed {
                        Some(installed) => texts.size(installed.bytes),
                        None => texts.absent.clone(),
                    });
                });
            });
            ui.add(Label::new(RichText::new(help).weak().small()).wrap());
        });
    }
}
