//! La souris est une main sur tout ce qui se clique (RG-739).

use eframe::egui::{CursorIcon, Rect, accesskit::Role};
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

const CLICKABLE: [Role; 7] = [
    Role::Tab,
    Role::Button,
    Role::CheckBox,
    Role::RadioButton,
    Role::Switch,
    Role::ComboBox,
    Role::ColorWell,
];

/// Le thread d'un outil peut répondre pendant une mesure, et déplacer des éléments : elle recommence alors.
const MOST_TRIES: usize = 10;

/// Les éléments actifs, entiers dans la fenêtre, où la souris garde un autre curseur. Chacun est nommé, pour
/// que l'échec du test dise lequel corriger.
pub fn without_a_hand<T>(harness: &mut Harness<'_, T>) -> Vec<String> {
    for _ in 0..MOST_TRIES {
        let places = clickable(harness);
        assert!(!places.is_empty(), "nothing to click");
        let mut missed = places.clone();
        missed.retain(|(_, area)| {
            harness.hover_at(area.center());
            harness.run_steps(2);
            harness.output().platform_output.cursor_icon != CursorIcon::PointingHand
        });
        harness.remove_cursor();
        harness.run_steps(2);
        if clickable(harness) == places {
            return missed.into_iter().map(|(name, _)| name).collect();
        }
    }
    panic!("the window never stops moving");
}

fn clickable<T>(harness: &Harness<'_, T>) -> Vec<(String, Rect)> {
    let window = harness.ctx.content_rect();
    let mut found = Vec::new();
    for role in CLICKABLE {
        for node in harness.query_all_by_role(role) {
            let (area, node) = (node.rect(), node.accesskit_node());
            if !node.is_disabled() && window.contains_rect(area) && area.is_positive() {
                let name = node.label().unwrap_or_default();
                found.push((format!("{role:?} {name}"), area));
            }
        }
    }
    found
}
