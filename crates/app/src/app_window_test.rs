//! La place de la fenêtre, retenue à la fermeture (F-09, RG-486, RG-487).

use eframe::egui::{Rect, ViewportEvent, ViewportId, ViewportInfo, pos2, vec2};
use egui_kittest::Harness;

use super::{app_test::open_with_tools, *};
use crate::{
    core::updates::updates_test::FakeUpdater, system::folder::SETTINGS_FILE, test_bench::TestFolder,
};

fn open(folder: &TestFolder) -> Harness<'static, App> {
    let updater = FakeUpdater::answering([]);
    open_with_tools(folder.app_folder(), |_| Vec::new(), 900.0, updater)
}

/// Une image, avec ce que Windows dit de la fenêtre.
fn step(harness: &mut Harness<'_, App>, change: impl FnOnce(&mut ViewportInfo)) {
    let viewports = &mut harness.input_mut().viewports;
    change(viewports.entry(ViewportId::ROOT).or_default());
    harness.step();
}

/// Sur un écran au zoom de 150 % : `x` et `y` en points, comme les donne egui.
fn shown_at(x: f32, y: f32, width: f32, height: f32) -> impl FnOnce(&mut ViewportInfo) {
    move |window| {
        let place = Rect::from_min_size(pos2(x, y), vec2(width, height));
        window.native_pixels_per_point = Some(1.5);
        window.outer_rect = Some(place);
        window.inner_rect = Some(place);
        window.maximized = Some(false);
        window.minimized = Some(false);
    }
}

fn close(window: &mut ViewportInfo) {
    window.events.push(ViewportEvent::Close);
}

fn kept(folder: &TestFolder) -> Option<WindowPlace> {
    SettingsStore::load(&folder.app_folder()).0.values.window
}

const NORMAL: WindowPlace = WindowPlace {
    x: -600.0,
    y: 150.0,
    width: 1200.0,
    height: 800.0,
    maximized: false,
};

// RG-486 : la position est retenue en pixels, la taille en points, et seulement à la fermeture.
#[test]
fn closing_keeps_the_place_of_the_window() {
    let folder = TestFolder::new();
    let mut harness = open(&folder);
    step(&mut harness, shown_at(-400.0, 100.0, 1200.0, 800.0));
    assert_eq!(kept(&folder), None);
    step(&mut harness, close);
    assert_eq!(kept(&folder), Some(NORMAL));
}

// RG-487 : agrandie, la fenêtre garde sa place d'avant, même d'une ouverture à l'autre.
#[test]
fn a_maximized_window_keeps_its_former_place() {
    let folder = TestFolder::new();
    let maximized = |window: &mut ViewportInfo| {
        shown_at(0.0, 0.0, 1920.0, 1040.0)(window);
        window.maximized = Some(true);
    };
    let mut harness = open(&folder);
    step(&mut harness, shown_at(-400.0, 100.0, 1200.0, 800.0));
    step(&mut harness, maximized);
    step(&mut harness, close);
    let expected = Some(WindowPlace {
        maximized: true,
        ..NORMAL
    });
    assert_eq!(kept(&folder), expected);

    let mut harness = open(&folder);
    step(&mut harness, maximized);
    step(&mut harness, close);
    assert_eq!(kept(&folder), expected);
}

// RG-487 : fermée depuis la barre des tâches, la fenêtre garde sa place et son agrandissement.
#[test]
fn a_minimized_window_keeps_its_place() {
    for is_maximized in [false, true] {
        let folder = TestFolder::new();
        let mut harness = open(&folder);
        step(&mut harness, shown_at(-400.0, 100.0, 1200.0, 800.0));
        step(&mut harness, |window| window.maximized = Some(is_maximized));
        step(&mut harness, |window| {
            window.minimized = Some(true);
            window.maximized = Some(false);
            window.outer_rect = None;
            window.inner_rect = None;
        });
        step(&mut harness, close);
        let expected = WindowPlace {
            maximized: is_maximized,
            ..NORMAL
        };
        assert_eq!(kept(&folder), Some(expected));
    }
}

// RG-486 : sans changement, le fichier n'est pas réécrit.
#[test]
fn an_unmoved_window_writes_nothing() {
    let folder = TestFolder::new();
    for _ in 0..2 {
        let mut harness = open(&folder);
        step(&mut harness, shown_at(-400.0, 100.0, 1200.0, 800.0));
        step(&mut harness, close);
        assert_eq!(kept(&folder), Some(NORMAL));
        let file = folder.path().join(SETTINGS_FILE);
        std::fs::write(
            &file,
            std::fs::read_to_string(&file).expect("settings") + "# note\n",
        )
        .expect("settings edited");
    }
    let text = std::fs::read_to_string(folder.path().join(SETTINGS_FILE)).expect("settings");
    assert_eq!(text.matches("# note").count(), 2);
}

// Limite de l'ADR 0051 : dossier non modifiable, l'appli se ferme quand même.
#[test]
fn a_read_only_folder_does_not_hold_the_window() {
    let folder = TestFolder::new();
    folder.set_read_only(true);
    let mut harness = open(&folder);
    step(&mut harness, shown_at(-400.0, 100.0, 1200.0, 800.0));
    step(&mut harness, close);
    let output = harness.output();
    let commands = &output.viewport_output[&ViewportId::ROOT].commands;
    assert!(!commands.contains(&ViewportCommand::CancelClose));
    folder.set_read_only(false);
    assert_eq!(kept(&folder), None);
}

// RG-694 : egui donne des points deux fois plus grands à 200 %. La place retenue est la même.
#[test]
fn the_app_zoom_does_not_change_the_kept_place() {
    let folder = TestFolder::new();
    let (mut store, _) = SettingsStore::load(&folder.app_folder());
    store.values.zoom = 200;
    store.save().expect("settings saved");
    let mut harness = open(&folder);
    harness.step();
    assert_eq!(harness.ctx.zoom_factor(), 2.0);
    step(&mut harness, shown_at(-200.0, 50.0, 600.0, 400.0));
    step(&mut harness, close);
    assert_eq!(kept(&folder), Some(NORMAL));
}
