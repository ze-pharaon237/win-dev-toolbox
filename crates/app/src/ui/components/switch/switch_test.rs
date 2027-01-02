use eframe::egui::{Key, accesskit::Toggled};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

use super::*;

/// La réponse affichée, et si l'appelant accepte d'en changer.
type State = (bool, bool);

fn harness(accepts: bool) -> Harness<'static, State> {
    Harness::new_ui_state(
        |ui, (is_on, accepts): &mut State| {
            if let Some(wanted) = show(ui, "Réglage", *is_on)
                && *accepts
            {
                *is_on = wanted;
            }
        },
        (false, accepts),
    )
}

fn click(harness: &mut Harness<'_, State>) {
    harness.get_by_role(Role::Switch).click();
    harness.run();
}

/// Ce qu'un lecteur d'écran annonce.
fn is_announced_on(harness: &Harness<'_, State>) -> bool {
    let switch = harness.get_by_role_and_label(Role::Switch, "Réglage");
    switch.accesskit_node().toggled() == Some(Toggled::True)
}

// RG-695, RG-703
#[test]
fn a_click_changes_the_answer() {
    let mut harness = harness(true);
    for expected in [true, false] {
        click(&mut harness);
        assert_eq!(harness.state().0, expected);
        assert_eq!(is_announced_on(&harness), expected);
    }
}

// RG-695 : la réponse à une confirmation n'est pas encore donnée, ou elle est « non ».
#[test]
fn it_does_not_move_when_the_change_is_refused() {
    let mut harness = harness(false);
    click(&mut harness);
    assert!(!is_announced_on(&harness));
}

// RG-703
#[test]
fn the_keyboard_changes_it_too() {
    let mut harness = harness(true);
    harness.key_press(Key::Tab);
    harness.run();
    assert!(harness.get_by_role(Role::Switch).is_focused());
    harness.key_press(Key::Space);
    harness.run();
    assert!(harness.state().0);
}

// RG-704 : `run` échoue si l'appli se redessine sans arrêt.
#[test]
fn the_animation_ends() {
    let mut harness = harness(true);
    harness.get_by_role(Role::Switch).click();
    let images = harness.run();
    let seconds = images as f32 * harness.ctx.input(|input| input.predicted_dt);
    assert!(seconds < 1.0, "{images} images");
}
