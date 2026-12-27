// Pas de console noire derrière la fenêtre, sauf en débogage.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    panic::{self, AssertUnwindSafe},
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use eframe::egui;

use crate::{app::App, i18n::Language};

mod app;
mod home;
mod i18n;
mod settings;
mod startup_error;
mod style;
mod theme;
mod title_bar;
mod tools;
mod window;

#[cfg(test)]
mod main_test;
#[cfg(test)]
mod source_rules_test;

pub const APP_NAME: &str = "NgBlays - Dev ToolBox";
// RG-04 : taille à l'ouverture et taille minimale.
const INITIAL_SIZE: [f32; 2] = [1100.0, 720.0];
const MIN_SIZE: [f32; 2] = [900.0, 600.0];

/// RG-04 : taille de la fenêtre, redimensionnable par défaut. RG-64 : l'appli dessine sa barre.
fn viewport() -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_inner_size(INITIAL_SIZE)
        .with_min_inner_size(MIN_SIZE)
        .with_decorations(false)
}

/// Lance `run` et dit si l'affichage a échoué au démarrage (RG-17). Sans OpenGL, egui renvoie
/// une erreur ou panique, selon le cas. Une panique plus tard n'est pas une erreur de démarrage :
/// elle continue son chemin.
fn failed_to_start(started: &AtomicBool, run: impl FnOnce() -> eframe::Result) -> bool {
    match panic::catch_unwind(AssertUnwindSafe(run)) {
        Ok(result) => result.is_err(),
        Err(_) if !started.load(Ordering::Relaxed) => true,
        Err(payload) => panic::resume_unwind(payload),
    }
}

fn main() -> ExitCode {
    // RG-59 : au premier lancement, la langue est celle de Windows.
    let language = Language::from_locale(sys_locale::get_locale().as_deref());
    let options = eframe::NativeOptions {
        viewport: viewport(),
        ..Default::default()
    };
    let started = Arc::new(AtomicBool::new(false));
    let app_started = Arc::clone(&started);

    let failed = failed_to_start(&started, || {
        eframe::run_native(
            APP_NAME,
            options,
            Box::new(move |cc| {
                window::add_shadow(cc);
                let app = App::new(&cc.egui_ctx, tools::all(), language, app_started);
                Ok(Box::new(app))
            }),
        )
    });
    if failed {
        startup_error::show(APP_NAME, &language.texts().startup.display_error);
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
