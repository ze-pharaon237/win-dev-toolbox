//! Règles sur le code lui-même, que le compilateur ne peut pas vérifier.

use std::{fs, path::Path};

/// Donne chaque ligne de code, hors tests et commentaires, avec son emplacement.
fn code_lines(folder: &Path, visit: &mut impl FnMut(&str, &str)) {
    for entry in fs::read_dir(folder).expect("readable source folder") {
        let path = entry.expect("readable entry").path();
        let name = path.display().to_string();
        if path.is_dir() {
            code_lines(&path, visit);
        } else if name.ends_with(".rs") && !name.ends_with("_test.rs") {
            let source = fs::read_to_string(&path).expect("readable source file");
            for (number, line) in source.lines().enumerate() {
                if !line.trim_start().starts_with("//") {
                    visit(&format!("{name}:{}", number + 1), line);
                }
            }
        }
    }
}

fn violations(is_forbidden: impl Fn(&str, &str) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    code_lines(&folder, &mut |place, line| {
        if is_forbidden(place, line) {
            found.push(format!("{place}: {}", line.trim()));
        }
    });
    found
}

fn uses_a_color(line: &str) -> bool {
    ["Color32", "Rgba", "Hsva", "hex_color!"]
        .iter()
        .any(|word| line.contains(word))
}

/// Un texte entre guillemets donné directement à un élément affiché.
fn shows_a_literal(line: &str) -> bool {
    [
        "label(\"",
        "heading(\"",
        "button(\"",
        "strong(\"",
        "weak(\"",
        "small(\"",
        "on_hover_text(\"",
        "hint_text(\"",
        "Button::new(\"",
        "Label::new(\"",
        "RichText::new(\"",
    ]
    .iter()
    .any(|call| line.contains(call))
}

/// Les composants réseau de Windows. `std::net` est refusé par clippy.toml.
fn uses_the_network(line: &str) -> bool {
    ["Networking", "WinHttp", "WinInet", "WinSock"]
        .iter()
        .any(|word| line.contains(word))
}

// Les contrôles eux-mêmes sont vérifiés : une faute de frappe laisserait tout passer.
#[test]
fn the_checks_detect_a_violation() {
    assert!(uses_a_color("let red = Color32::from_rgb(255, 0, 0);"));
    assert!(shows_a_literal("ui.label(\"Bonjour\");"));
    assert!(!shows_a_literal("ui.label(&texts.title);"));
    assert!(uses_the_network(
        "use windows_sys::Win32::Networking::WinHttp;"
    ));
}

// RG-39 : aucune couleur hors de theme.rs.
#[test]
fn colors_only_come_from_themes() {
    let found = violations(|place, line| !place.contains("src/ui/theme.rs:") && uses_a_color(line));
    assert!(found.is_empty(), "{found:#?}");
}

// RG-60 : aucun texte affiché écrit directement dans le code.
#[test]
fn displayed_texts_only_come_from_locales() {
    let found = violations(|_place, line| shows_a_literal(line));
    assert!(found.is_empty(), "{found:#?}");
}

// RG-12, RG-23 : seul updater.exe se connecte.
#[test]
fn the_app_never_uses_the_network() {
    let found = violations(|_place, line| uses_the_network(line));
    assert!(found.is_empty(), "{found:#?}");
}
