//! La fenêtre de l'appli : la barre de titre en haut, la page choisie dessous (F-01).

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use eframe::egui::{self, CentralPanel, Frame, Margin, ScrollArea};

use crate::{home, i18n::Language, settings, style, theme, title_bar, tools::Tool, window};

#[cfg(test)]
#[path = "app_test.rs"]
mod app_test;

/// La page affichée. Un outil est désigné par sa place dans la liste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Home,
    Settings,
    Tool(usize),
}

pub struct App {
    tools: Vec<Box<dyn Tool>>,
    view: View,
    language: Language,
    /// Passe à vrai dès la première image : l'affichage a donc démarré (RG-17).
    started: Arc<AtomicBool>,
}

impl App {
    pub fn new(
        ctx: &egui::Context,
        tools: Vec<Box<dyn Tool>>,
        language: Language,
        started: Arc<AtomicBool>,
    ) -> Self {
        style::install(ctx);
        theme::install(ctx);
        Self {
            tools,
            // RG-01 : l'appli s'ouvre sur l'accueil, sans outil choisi.
            view: View::Home,
            language,
            started,
        }
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        // Relevée avant les panneaux, qui réduisent la zone libre.
        let whole_window = ui.max_rect();
        title_bar::show(ui, &mut self.view, &self.tools, self.language);
        let frame = Frame::new()
            .fill(ui.visuals().panel_fill)
            .inner_margin(Margin::same(style::PAGE_MARGIN));
        CentralPanel::default().frame(frame).show(ui, |ui| {
            // Chaque page a sa propre position de défilement.
            ScrollArea::vertical()
                .id_salt(match self.view {
                    View::Home => "home".to_owned(),
                    View::Settings => "settings".to_owned(),
                    View::Tool(index) => format!("tool_{index}"),
                })
                .auto_shrink(false)
                .show(ui, |ui| self.page(ui));
        });
        window::resize_from_edges(ui, whole_window);
    }

    fn page(&mut self, ui: &mut egui::Ui) {
        match self.view {
            View::Home => home::show(ui, &mut self.view, &self.tools, self.language),
            View::Settings => settings::show(ui, &mut self.language),
            View::Tool(index) => {
                // RG-03 : l'outil reste en mémoire, son contenu est donc conservé.
                if let Some(tool) = self.tools.get_mut(index) {
                    tool.ui(ui, self.language);
                }
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.started.store(true, Ordering::Relaxed);
        self.show(ui);
    }
}
