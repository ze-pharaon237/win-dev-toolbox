use eframe::egui::{Vec2, accesskit::Toggled};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

use super::*;

const NAMES: [&str; 3] = ["Un", "Deux", "Trois"];

/// Trois onglets, puis un bouton. L'état est la place de l'onglet affiché.
fn harness(width: f32) -> Harness<'static, usize> {
    Harness::builder()
        .with_size(Vec2::new(width, 300.0))
        .build_ui_state(
            |ui, current: &mut usize| {
                if let Some(chosen) = show(ui, &NAMES, *current) {
                    *current = chosen;
                }
                let _ = ui.button("Après");
            },
            0,
        )
}

fn press(harness: &mut Harness<'_, usize>, key: Key) {
    harness.key_press(key);
    harness.run();
}

// RG-705 : un clic choisit, et un lecteur d'écran annonce lequel est affiché.
#[test]
fn a_click_shows_a_tab() {
    let mut harness = harness(400.0);
    for (index, name) in NAMES.iter().enumerate().rev() {
        harness.get_by_role_and_label(Role::Tab, name).click();
        harness.run();
        assert_eq!(*harness.state(), index);
        for other in NAMES {
            let tab = harness.get_by_role_and_label(Role::Tab, other);
            let is_shown = tab.accesskit_node().toggled() == Some(Toggled::True);
            assert_eq!(is_shown, other == *name, "{other}");
        }
    }
}

// RG-711 : `Tab` y va et en sort, `←` et `→` changent d'onglet et s'arrêtent au bord.
#[test]
fn the_arrows_change_the_tab() {
    let mut harness = harness(400.0);
    press(&mut harness, Key::Tab);
    for (key, expected) in [
        (Key::ArrowLeft, 0),
        (Key::ArrowRight, 1),
        (Key::ArrowRight, 2),
        (Key::ArrowRight, 2),
        (Key::ArrowLeft, 1),
    ] {
        press(&mut harness, key);
        assert_eq!(*harness.state(), expected, "{key:?}");
        let shown = harness.get_by_role_and_label(Role::Tab, NAMES[expected]);
        assert!(shown.is_focused(), "{key:?}");
    }
    press(&mut harness, Key::Tab);
    assert!(harness.get_by_label("Après").is_focused());
    press(&mut harness, Key::ArrowRight);
    assert_eq!(*harness.state(), 1);
}

// RG-711 : sans assez de place, les onglets passent à la ligne.
#[test]
fn the_tabs_wrap_in_a_narrow_page() {
    let harness = harness(130.0);
    let place = |name| harness.get_by_role_and_label(Role::Tab, name).rect();
    let (first, last) = (place("Un"), place("Trois"));
    assert!(last.top() >= first.bottom());
    assert!(last.right() <= 130.0);
    assert!(harness.get_by_label("Après").rect().top() >= last.bottom());
}
