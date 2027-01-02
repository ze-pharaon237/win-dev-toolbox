use eframe::egui::{Event, Key, PointerButton, Pos2};
use egui_kittest::kittest::{NodeT, Queryable};

use super::*;
use crate::test_bench::{ToolWindow, WindowBuilder};

/// Le temps d'une image, en secondes.
const STEP: f32 = 0.02;

/// Toutes les valeurs rendues, la première étant celle du départ.
type State = Vec<u32>;

fn harness(start: u32) -> ToolWindow<State> {
    WindowBuilder::new()
        .step(STEP)
        .build(vec![start], |ui, values: &mut State| {
            let picker = NumberPicker {
                value: *values.last().expect("a start"),
                limits: 5..=100,
                step: 1,
                units: ["jour", "jours"],
                less: "Diminuer",
                more: "Augmenter",
            };
            ui.horizontal(|ui| {
                if let Some(value) = picker.show(ui, "Durée") {
                    values.push(value);
                }
            });
        })
}

fn type_number(harness: &mut ToolWindow<State>, text: &str, end: Key) {
    harness.get_by_role(Role::SpinButton).focus();
    harness.run();
    harness.event(Event::Text(text.to_owned()));
    harness.run();
    harness.key_press(end);
    harness.run();
}

fn shown(harness: &ToolWindow<State>) -> String {
    let field = harness.get_by_role_and_label(Role::SpinButton, "Durée (jours)");
    field.accesskit_node().value().unwrap_or_default()
}

fn press(harness: &mut ToolWindow<State>, at: Pos2, pressed: bool) {
    harness.event(Event::PointerMoved(at));
    harness.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    });
    harness.step();
}

// RG-696 : un pas par clic, et le bouton est désactivé à sa limite.
#[test]
fn a_click_moves_by_one_step_up_to_the_limit() {
    for (start, name, limit) in [(6, "Diminuer", 5), (99, "Augmenter", 100)] {
        let mut harness = harness(start);
        for _ in 0..3 {
            harness.get_by_label(name).click();
            harness.run();
        }
        assert_eq!(harness.state()[..], [start, limit]);
        let button = harness.get_by_label(name);
        assert!(button.accesskit_node().is_disabled(), "{name}");
    }
}

// RG-696 : la valeur défile, et n'est appliquée qu'une fois, au relâchement.
#[test]
fn a_held_button_keeps_moving_and_answers_once() {
    let mut harness = harness(30);
    let at = harness.get_by_label("Diminuer").rect().center();
    press(&mut harness, at, true);
    harness.run_steps(60);
    assert_eq!(harness.state()[..], [30]);
    let reached: u32 = shown(&harness).parse().expect("a number");
    assert!((10..25).contains(&reached), "{reached}");
    press(&mut harness, at, false);
    harness.run();
    // Un pas peut tomber pendant la dernière image.
    let values = harness.state().clone();
    assert_eq!(values.len(), 2, "{values:?}");
    assert!(reached - values[1] <= 1, "{values:?} {reached}");
    assert_eq!(shown(&harness), values[1].to_string());
}

// RG-696 : gardé appuyé, il s'arrête à la limite.
#[test]
fn a_held_button_stops_at_the_limit() {
    let mut harness = harness(8);
    let at = harness.get_by_label("Diminuer").rect().center();
    press(&mut harness, at, true);
    harness.run_steps(60);
    assert_eq!(shown(&harness), "5");
    press(&mut harness, at, false);
    harness.run();
    assert_eq!(harness.state()[..], [8, 5]);
}

// RG-696 : le premier chiffre remplace le nombre. Hors limites, c'est la plus proche.
#[test]
fn a_typed_number_is_kept_within_the_limits() {
    for (typed, expected) in [
        ("42", 42),
        (" 42 ", 42),
        ("4", 5),
        ("0", 5),
        ("-7", 5),
        ("101", 100),
        ("999999999999", 100),
    ] {
        for end in [Key::Enter, Key::Tab] {
            let mut harness = harness(30);
            type_number(&mut harness, typed, end);
            assert_eq!(harness.state()[..], [30, expected], "{typed} {end:?}");
            assert_eq!(shown(&harness), expected.to_string());
        }
    }
}

// RG-696 : `Échap`, et un texte qui n'est pas un nombre.
#[test]
fn an_abandoned_or_wrong_text_changes_nothing() {
    for (typed, end) in [
        ("42", Key::Escape),
        ("abc", Key::Enter),
        ("4x", Key::Enter),
        ("4,5", Key::Enter),
        (" ", Key::Enter),
    ] {
        let mut harness = harness(30);
        type_number(&mut harness, typed, end);
        assert_eq!(harness.state()[..], [30], "{typed}");
        assert_eq!(shown(&harness), "30");
    }
}

// RG-696 : un clic ailleurs valide. Sur un bouton, le pas part du nombre saisi.
#[test]
fn a_click_on_a_button_starts_from_the_typed_number() {
    let mut harness = harness(30);
    harness.get_by_role(Role::SpinButton).focus();
    harness.run();
    harness.event(Event::Text("50".to_owned()));
    harness.run();
    let at = harness.get_by_label("Augmenter").rect().center();
    press(&mut harness, at, true);
    press(&mut harness, at, false);
    harness.run();
    assert_eq!(harness.state().last(), Some(&51));
}

// RG-697 : une valeur écrite à la main dans le fichier reste, tant que je n'y touche pas.
#[test]
fn a_value_beyond_the_limits_is_kept() {
    let mut harness = harness(1000);
    harness.get_by_role(Role::SpinButton).focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(harness.state()[..], [1000]);
    harness.get_by_label("Diminuer").click();
    harness.run();
    assert_eq!(harness.state()[..], [1000, 100]);
}

// RG-703 : `−`, la valeur, puis `+`, sans la souris.
#[test]
fn the_keyboard_follows_the_screen() {
    let mut harness = harness(30);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("Diminuer").is_focused());
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(harness.state().last(), Some(&29));
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_role(Role::SpinButton).is_focused());
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_label("Augmenter").is_focused());
}
