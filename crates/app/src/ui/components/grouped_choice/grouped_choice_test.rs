use eframe::egui::{Key, accesskit::Toggled};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

use super::*;

const CHOICES: [(u8, &str); 3] = [(1, "Un"), (2, "Deux"), (3, "Trois")];

/// La réponse choisie, et si les choix sont actifs.
type State = (u8, bool);

fn harness(is_enabled: bool) -> Harness<'static, State> {
    Harness::new_ui_state(
        |ui, (current, is_enabled): &mut State| {
            if let Some(chosen) = show(ui, *current, &CHOICES, *is_enabled) {
                *current = chosen;
            }
        },
        (1, is_enabled),
    )
}

/// Ce qu'un lecteur d'écran annonce comme choisi.
fn announced(harness: &Harness<'_, State>) -> Vec<&'static str> {
    let is_chosen = |name: &&str| {
        let node = harness.get_by_role_and_label(Role::RadioButton, name);
        node.accesskit_node().toggled() == Some(Toggled::True)
    };
    let names = CHOICES.iter().map(|(_, name)| *name);
    names.filter(is_chosen).collect()
}

// RG-698 : une seule réponse à la fois.
#[test]
fn a_click_chooses_one_answer() {
    let mut harness = harness(true);
    assert_eq!(announced(&harness), ["Un"]);
    harness.get_by_label("Trois").click();
    harness.run();
    assert_eq!(harness.state().0, 3);
    assert_eq!(announced(&harness), ["Trois"]);
}

// RG-703 : sans la souris, dans l'ordre de l'écran.
#[test]
fn the_keyboard_chooses_too() {
    let mut harness = harness(true);
    for _ in 0..2 {
        harness.key_press(Key::Tab);
        harness.run();
    }
    assert!(harness.get_by_label("Deux").is_focused());
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(harness.state().0, 2);
}

// RG-720 : grisés, ils ne répondent plus, mais la réponse choisie se voit toujours.
#[test]
fn disabled_choices_do_not_answer() {
    let mut harness = harness(false);
    harness.get_by_label("Deux").click();
    harness.run();
    assert_eq!(harness.state().0, 1);
    assert_eq!(announced(&harness), ["Un"]);
}
