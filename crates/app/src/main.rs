// Pas de console noire derrière la fenêtre, sauf en débogage.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

#[cfg(test)]
mod main_test;

const APP_NAME: &str = "NgBlays - Dev ToolBox";
// RG-04 : taille à l'ouverture et taille minimale.
const INITIAL_SIZE: [f32; 2] = [1100.0, 720.0];
const MIN_SIZE: [f32; 2] = [900.0, 600.0];

/// F-01 : la fenêtre de l'appli. Vide pour l'instant, l'accueil (F-11) arrive à la livraison 2.
struct App;

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |_ui| {});
    }
}

/// RG-04 : taille de la fenêtre, redimensionnable par défaut.
fn viewport() -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_inner_size(INITIAL_SIZE)
        .with_min_inner_size(MIN_SIZE)
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: viewport(),
        ..Default::default()
    };
    eframe::run_native(APP_NAME, options, Box::new(|_cc| Ok(Box::new(App))))
}
