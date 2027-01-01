//! Règles sur le code lui-même, que le compilateur ne peut pas vérifier.

use std::{fs, path::Path};

/// Donne chaque ligne de code, hors tests et commentaires, avec son emplacement.
fn code_lines(folder: &Path, visit: &mut impl FnMut(&str, &str)) {
    for entry in fs::read_dir(folder).expect("readable source folder") {
        let path = entry.expect("readable entry").path();
        let name = path.display().to_string();
        // Le banc d'essai commun n'est que pour les tests.
        if path.ends_with("test_bench") {
            continue;
        }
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

fn violations(mut is_forbidden: impl FnMut(&str, &str) -> bool) -> Vec<String> {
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

/// RG-19 : les règles d'un outil, dans `domain/`, et le thread de calcul.
fn is_logic(place: &str) -> bool {
    (place.contains("/tools/") && place.contains("/domain/")) || place.contains("/core/worker.rs:")
}

/// Tutoiement, première personne, et les ordres qui ne se confondent pas avec un autre mot.
/// La liste ne voit pas tout : « ferme » ou « utilise » peuvent être autre chose qu'un ordre.
const FAMILIAR_WORDS: &str = "tu te toi ton ta tes je moi mon mes ajoute attends choisis clique coche \
    colle dépose écris garde libère mets recommence réessaie réinstalle relance vérifie";

fn is_familiar(french: &str) -> bool {
    french
        .split(|letter: char| !letter.is_alphabetic())
        .map(str::to_lowercase)
        .any(|word| {
            FAMILIAR_WORDS
                .split_whitespace()
                .any(|familiar| familiar == word)
        })
}

/// Les lignes en français de l'appli et de l'installeur, sans les commentaires.
fn french_texts() -> Vec<String> {
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |path: &str| fs::read_to_string(crate_folder.join(path)).expect("readable texts");
    let mut lines = Vec::new();
    for path in [
        "locales/fr.toml",
        "src/tools/ansible_vault/locales/fr.toml",
        "src/tools/jwt/locales/fr.toml",
        "src/tools/notepad/locales/fr.toml",
        "src/tools/trivy/locales/fr.toml",
    ] {
        let source = read(path);
        lines.extend(
            source
                .lines()
                .filter(|line| !line.starts_with('#'))
                .map(String::from),
        );
    }
    let installer = read("../../installer/texts.nsh");
    lines.extend(
        installer
            .lines()
            .filter(|line| line.contains("LANG_FRENCH"))
            .map(String::from),
    );
    lines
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
    assert!(is_logic("src/tools/jwt/domain/signing/key/mod.rs:3"));
    assert!(!is_logic("src/tools/jwt/ui/page.rs:3"));
    assert!(is_familiar("Calcul annulé. Tes textes sont toujours là."));
    assert!(is_familiar("Colle un vault à gauche."));
    assert!(!is_familiar(
        "Coller un vault à gauche. Les textes saisis sont conservés."
    ));
}

// RG-39 : aucune couleur hors de theme.rs.
#[test]
fn colors_only_come_from_themes() {
    let found = violations(|place, line| !place.contains("src/ui/theme.rs:") && uses_a_color(line));
    assert!(found.is_empty(), "{found:#?}");
}

/// Les noms des sections de ce fichier de thème.
fn sections(theme: &Path) -> Vec<String> {
    let source = fs::read_to_string(theme).expect("readable theme");
    let names = source.lines().filter_map(|line| line.strip_prefix('['));
    names.map(|name| name.replace(']', "")).collect()
}

// RG-626, RG-627 : les couleurs d'un outil ne sont citées que dans son dossier.
#[test]
fn the_colors_of_a_tool_stay_in_its_folder() {
    let crate_folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let general = sections(&crate_folder.join("themes/dark.toml"));
    assert_eq!(general, ["colors", "syntax"]);
    let tools = fs::read_dir(crate_folder.join("src/tools")).expect("readable tools folder");
    let mut seen = 0;
    for tool in tools.map(|entry| entry.expect("readable entry").path()) {
        if !tool.is_dir() {
            continue;
        }
        let owner = format!("{}/", tool.display());
        for section in sections(&tool.join("themes/dark.toml")) {
            seen += 1;
            let quoted = format!("\"{section}\"");
            let found =
                violations(|place, line| !place.starts_with(&owner) && line.contains(&quoted));
            assert!(found.is_empty(), "{found:#?}");
        }
    }
    assert_eq!(seen, 8);
}

// RG-60 : aucun texte affiché écrit directement dans le code.
#[test]
fn displayed_texts_only_come_from_locales() {
    let found = violations(|_place, line| shows_a_literal(line));
    assert!(found.is_empty(), "{found:#?}");
}

// RG-19 : la logique ne dépend pas d'egui.
#[test]
fn the_logic_does_not_use_egui() {
    let mut seen = 0;
    let found = violations(|place, line| {
        seen += usize::from(is_logic(place));
        is_logic(place) && line.contains("egui::")
    });
    assert!(found.is_empty(), "{found:#?}");
    // Un dossier renommé ne doit pas vider ce contrôle.
    assert!(seen > 10_000, "{seen}");
}

// RG-12, RG-23 : seul updater.exe se connecte.
#[test]
fn the_app_never_uses_the_network() {
    let found = violations(|_place, line| uses_the_network(line));
    assert!(found.is_empty(), "{found:#?}");
}

// RG-534 : un texte affiché en français ne tutoie jamais.
#[test]
fn french_texts_are_neutral() {
    let texts = french_texts();
    assert!(texts.iter().any(|line| line.contains("WELCOME_TEXT")));
    let found: Vec<_> = texts.iter().filter(|line| is_familiar(line)).collect();
    assert!(found.is_empty(), "{found:#?}");
}
