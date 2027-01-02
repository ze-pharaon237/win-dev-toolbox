//! RG-769 : ce que le champ montre, et ce qu'il laisse derrière lui.

use eframe::egui::{Modifiers, accesskit::Role};
use egui_kittest::{Harness, kittest::NodeT, kittest::Queryable};

use super::*;

const NAME: &str = "Mot de passe";

fn harness() -> Harness<'static, Secret> {
    let show = |ui: &mut Ui, secret: &mut Secret| {
        show(ui, NAME, secret);
    };
    let mut harness = Harness::new_ui_state(show, Secret::default());
    field(&harness).click();
    harness.run();
    harness
}

fn field<'a>(harness: &'a Harness<'_, Secret>) -> egui_kittest::Node<'a> {
    harness.get_by_role_and_label(Role::PasswordInput, NAME)
}

fn type_text(harness: &mut Harness<'_, Secret>, text: &str) {
    harness.event(Event::Text(text.to_owned()));
    harness.step();
}

#[test]
fn typing_ends_at_the_end_and_erases_from_the_end() {
    let mut harness = harness();
    type_text(&mut harness, "aé");
    harness.event(Event::Paste("b\r\n".to_owned()));
    harness.step();
    assert_eq!(harness.state().bytes(), "aéb".as_bytes());
    harness.key_press(Key::Backspace);
    harness.step();
    harness.key_press(Key::Backspace);
    harness.step();
    assert_eq!(harness.state().bytes(), b"a");
    type_text(&mut harness, "cd");
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Backspace);
    harness.step();
    assert!(harness.state().is_empty());
}

// Sans le clavier, rien n'entre dans le champ.
#[test]
fn another_field_keeps_its_text() {
    let mut harness = Harness::new_ui_state(
        |ui, secret: &mut Secret| {
            show(ui, NAME, secret);
        },
        Secret::default(),
    );
    type_text(&mut harness, "a");
    assert!(harness.state().is_empty());
}

// Le texte n'est ni affiché, ni donné à un lecteur d'écran, ni laissé dans ce qu'egui a reçu.
#[test]
fn nothing_shows_the_text() {
    let mut harness = harness();
    type_text(&mut harness, "repère");
    assert_eq!(harness.state().count(), 6);
    let node = field(&harness);
    assert_eq!(node.accesskit_node().value(), None);
    harness.ctx.input(|input| {
        let events = input.events.iter().chain(&input.raw.events);
        let texts = events.filter(|event| matches!(event, Event::Text(text) if !text.is_empty()));
        assert_eq!(texts.count(), 0);
    });
    crate::test_bench::each_shape(&harness, |shape| {
        if let eframe::egui::Shape::Text(text) = shape {
            assert_eq!(text.galley.text(), NAME);
        }
    });
}
