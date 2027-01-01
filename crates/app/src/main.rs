// Pas de console noire derrière la fenêtre, sauf en débogage.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    env,
    panic::{self, AssertUnwindSafe},
    process::ExitCode,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use eframe::egui;
use update_protocol::UPDATE_FAILED;

use crate::{
    app::{App, Setup},
    core::{
        i18n::Language,
        logger::{self, Event, Logger},
        settings::SettingsStore,
        updates::Updater,
        window_place::MIN_SIZE,
    },
    system::{folder::AppFolder, single_instance::Lock, startup_error, window},
};

mod app;
mod core;
mod system;
mod tools;
mod ui;

#[cfg(test)]
mod locale_files_test;
#[cfg(test)]
mod main_test;
#[cfg(test)]
mod source_rules_test;
#[cfg(test)]
mod test_bench;

pub const APP_NAME: &str = "NgBlays - Dev ToolBox";
// RG-04 : taille à la première ouverture.
const INITIAL_SIZE: [f32; 2] = [1100.0, 720.0];
/// Le logo en 256 pixels, assez pour la barre des tâches, et léger en mémoire (evol-0010).
const WINDOW_ICON: &[u8] = include_bytes!("../assets/window-icon.png");

/// RG-04 : taille de la fenêtre, redimensionnable par défaut. RG-64 : l'appli dessine sa barre.
fn viewport() -> egui::ViewportBuilder {
    let icon = eframe::icon_data::from_png_bytes(WINDOW_ICON).expect("the built-in icon is valid");
    egui::ViewportBuilder::default()
        .with_icon(icon)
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
    let folder = AppFolder::locate();
    // RG-05 : si une fenêtre est déjà ouverte depuis ce dossier, elle passe devant et tout s'arrête ici.
    let lock = match folder.root().map(Lock::acquire) {
        Some(None) => return ExitCode::SUCCESS,
        Some(lock) => lock,
        None => None,
    };

    let (store, problem) = SettingsStore::load(&folder);
    let logger = Arc::new(Logger::new(&folder, &store.values));
    logger::log_crashes(&logger);
    logger.write(Event::Started);

    // RG-59 : tant que je n'ai pas choisi, la langue est celle de Windows.
    let system_language = Language::from_locale(sys_locale::get_locale().as_deref());
    let language = store.values.language.unwrap_or(system_language);
    let place = store.values.window;
    let started = Arc::new(AtomicBool::new(false));
    let tools = tools::all(&logger, &folder);
    let setup = Setup {
        update_program: Arc::new(Updater::new(&folder)),
        // RG-52 : écrit par updater.exe quand il rouvre l'ancienne version.
        update_failed: env::args_os().any(|arg| arg == UPDATE_FAILED),
        folder,
        store,
        problem,
        logger: Arc::clone(&logger),
        system_language,
        started: Arc::clone(&started),
    };
    let options = eframe::NativeOptions {
        viewport: viewport(),
        ..Default::default()
    };

    let failed = failed_to_start(&started, || {
        eframe::run_native(
            APP_NAME,
            options,
            Box::new(|cc| {
                window::add_shadow(cc);
                window::put_back(cc, place);
                if let Some(lock) = &lock {
                    let ctx = cc.egui_ctx.clone();
                    let logger = Arc::clone(&logger);
                    lock.on_second_launch(move || {
                        logger.write(Event::CalledBySecondLaunch);
                        window::bring_to_front(&ctx);
                    });
                }
                Ok(Box::new(App::new(&cc.egui_ctx, tools, setup)))
            }),
        )
    });
    if failed {
        logger.write(Event::DisplayFailed);
        startup_error::show(APP_NAME, &language.texts().startup.display_error);
        return ExitCode::FAILURE;
    }
    logger.write(Event::Stopped);
    ExitCode::SUCCESS
}
