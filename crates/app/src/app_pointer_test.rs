//! Ce que les Réglages et les outils ont en commun : le curseur, et rien de coupé à la taille minimale
//! (RG-695, RG-699, RG-739).

use eframe::egui::{Rect, accesskit::Role};
use egui_kittest::{Harness, kittest::NodeT, kittest::Queryable};

use super::{
    app_test::{click, open_section, open_with_tools},
    *,
};
use crate::{
    test_bench::{TestFolder, pointer},
    tools,
};

const SECTIONS: [[&str; 2]; 8] = [
    ["Apparence", "Appearance"],
    ["Journal", "Log"],
    ["Mises à jour", "Updates"],
    ["À propos", "About"],
    ["JWT", "JWT"],
    ["Ansible Vault", "Ansible Vault"],
    ["Trivy", "Trivy"],
    ["Bloc-notes", "Notepad"],
];

/// Les vrais outils, à la largeur minimale (RG-04). Assez haut pour voir tous les réglages sans défiler.
fn open(folder: &TestFolder, height: f32) -> Harness<'static, App> {
    let app_folder = folder.app_folder();
    let tools = |logger: &Arc<Logger>| tools::all(logger, &app_folder);
    let mut harness = open_with_tools(folder.app_folder(), tools, 900.0, Arc::default());
    // Les emojis viennent d'une police de Windows, absente ici.
    let tofu = egui::MissingGlyphPolicy::Tofu;
    harness.ctx.set_missing_glyph_policy(tofu);
    harness.set_size(egui::vec2(900.0, height));
    harness.run_steps(4);
    harness
}

// RG-739 : un nouvel élément dessiné à la main oublie facilement son curseur.
#[test]
fn the_mouse_is_a_hand_on_everything_clickable() {
    let folder = TestFolder::new();
    let mut harness = open(&folder, 2400.0);
    for [section, _] in SECTIONS {
        open_section(&mut harness, section);
        let missed = pointer::without_a_hand(&mut harness);
        assert!(missed.is_empty(), "{section}: {missed:#?}");
    }
    harness.state_mut().view = View::Home;
    harness.run_steps(4);
    let missed = pointer::without_a_hand(&mut harness);
    assert!(missed.is_empty(), "home: {missed:#?}");
    for index in 0..harness.state().tools.len() {
        harness.state_mut().view = View::Tool(index);
        harness.run_steps(4);
        let missed = pointer::without_a_hand(&mut harness);
        assert!(missed.is_empty(), "tool {index}: {missed:#?}");
    }
    // Le bloc-notes est le dernier : une note, et la barre de recherche.
    click(&mut harness, "Nouvelle note");
    harness.key_press_modifiers(egui::Modifiers::ALT, egui::Key::F);
    harness.run_steps(4);
    harness.get_by_label("Fermer la recherche (Échap)");
    let missed = pointer::without_a_hand(&mut harness);
    assert!(missed.is_empty(), "note: {missed:#?}");
}

/// Tout ce qui se lit ou se clique dans la rubrique affichée, à droite du menu.
fn places(harness: &Harness<'_, App>) -> Vec<(String, Rect)> {
    let mut found = Vec::new();
    for role in [
        Role::Label,
        Role::Button,
        Role::RadioButton,
        Role::CheckBox,
        Role::Switch,
        Role::ComboBox,
        Role::SpinButton,
    ] {
        for node in harness.query_all_by_role(role) {
            let (area, node) = (node.rect(), node.accesskit_node());
            if area.left() > 200.0 && area.top() > 40.0 && area.is_positive() {
                let name = node.label().or(node.value()).unwrap_or_default();
                found.push((format!("{role:?} {name}"), area));
            }
        }
    }
    found
}

// RG-695 à RG-699 : dans les deux langues, aucun élément ne sort de la fenêtre ni n'en touche un autre.
#[test]
fn nothing_overlaps_in_the_smallest_window() {
    let folder = TestFolder::new();
    let mut harness = open(&folder, 2400.0);
    for language in 0..2 {
        for names in SECTIONS {
            let section = names[language];
            open_section(&mut harness, section);
            let places = places(&harness);
            assert!(!places.is_empty(), "{section}");
            for (index, (name, area)) in places.iter().enumerate() {
                assert!(area.right() <= 900.0, "{section}: {name} {area:?}");
                for (other, place) in &places[index + 1..] {
                    let common = area.intersect(*place);
                    // Deux éléments voisins peuvent se toucher.
                    let is_over = common.width() > 1.0 && common.height() > 1.0;
                    assert!(!is_over, "{section}: {name} {area:?} / {other} {place:?}");
                }
            }
        }
        open_section(&mut harness, SECTIONS[0][language]);
        if language == 0 {
            click(&mut harness, "English");
        }
    }
}

// RG-695 : plus aucun choix entre oui et non.
#[test]
fn no_setting_asks_for_yes_or_no() {
    let folder = TestFolder::new();
    let mut harness = open(&folder, 2400.0);
    let mut switches = 0;
    for [section, _] in SECTIONS {
        open_section(&mut harness, section);
        switches += harness.query_all_by_role(Role::Switch).count();
        for answer in ["Oui", "Non", "Activé", "Incluses", "Ignorées"] {
            assert!(
                harness.query_by_label(answer).is_none(),
                "{section}: {answer}"
            );
        }
    }
    // Journal 1, JWT 2, Ansible Vault 1 ou 2, Trivy 3, Bloc-notes 4.
    assert!(switches >= 11, "{switches}");
}
