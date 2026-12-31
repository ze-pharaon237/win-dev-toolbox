//! La disposition de la page (evol-0003).

use super::*;

const LARGE: f32 = 1400.0;

fn bench(width: f32) -> Bench {
    let mut bench = Bench::new();
    bench.harness.set_size(vec2(width, 600.0));
    bench.harness.run();
    bench
}

/// Le nombre de rangées à l'écran du champ qui contient `text`.
fn rows(bench: &Bench, text: &str) -> usize {
    let shapes = &bench.harness.output().shapes;
    let mut fields = shapes.iter().filter_map(|clipped| match &clipped.shape {
        Shape::Text(shown) if shown.galley.text() == text => Some(shown.galley.rows.len()),
        _ => None,
    });
    fields.next().expect("a field")
}

// RG-511, RG-549 : une ligne si tout tient, sinon deux. Le mot de passe suit l'état, puis vient l'étiquette.
#[test]
fn the_bar_has_one_line_or_two() {
    for (width, is_one_line) in [(LARGE, true), (852.0, false)] {
        let mut bench = bench(width);
        bench.paste("Mot de passe", PASSWORD);
        bench.paste("Chiffré", &with_label(NAMED, "dev"));
        let password = bench.area("Mot de passe");
        let erase = bench.harness.get_by_label("Effacer").rect();
        assert_eq!(password.y_range().contains(erase.center().y), is_one_line);
        let state = format!("{} Déchiffré", icons::LOCK_OPEN);
        let state = bench.harness.get_by_label(&state).rect();
        if is_one_line {
            assert!(password.left() - state.right() < 150.0, "{password:?}");
        }
        let label = bench.harness.get_by_label("Vault ID : dev").rect();
        assert!(password.right() < label.left() && password.y_range().contains(label.center().y));
    }
}

// RG-511, RG-549 : un seul mot de passe pour tout le YAML est en haut. Plusieurs sont sous l'état.
#[test]
fn only_several_passwords_have_their_own_lines() {
    let mut bench = bench(LARGE);
    let two = |first: &str, second: &str| {
        value_for_tests("a: ", first, "un", PASSWORD)
            + &value_for_tests("b: ", second, "deux", PASSWORD)
    };
    bench.paste("Mot de passe", PASSWORD);
    for (labels, shown) in [(["", ""], None), (["dev", "dev"], Some("Vault ID : dev"))] {
        bench.paste_over("Chiffré", &two(labels[0], labels[1]));
        assert!(bench.shows("2 valeurs déchiffrées sur 2"));
        let erase = bench.harness.get_by_label("Effacer").rect();
        let password = bench.area("Mot de passe");
        assert!(password.y_range().contains(erase.center().y), "{labels:?}");
        assert!(!bench.shows("sans vault ID"));
        assert_eq!(bench.shows("Vault ID"), shown.is_some());
        assert!(shown.is_none_or(|shown| bench.shows(shown)));
    }
    // RG-214 : sans nommer une étiquette qui n'existe pas.
    let other = value_for_tests("c: ", "", "trois", "autre");
    bench.paste_over("Chiffré", &(two("", "") + &other));
    bench.paste_over("Mot de passe", "faux");
    assert!(bench.shows("Ce mot de passe ne modifie pas le fichier"));

    bench.paste_over("Chiffré", &two("", "dev"));
    let erase = bench.harness.get_by_label("Effacer").rect();
    for name in ["sans vault ID (1)", "dev (1)"] {
        assert!(bench.area(name).top() > erase.bottom(), "{name}");
    }
}

// RG-550 : l'avertissement suit l'état, pour un vault seul comme pour un YAML, sans rien recouvrir.
#[test]
fn a_label_that_ansible_ignores_is_noticed() {
    let ignored = |vault: &str| vault.replace(";1.1;AES256", ";1.1;AES256;dev");
    let text = format!("{} Vault ID ignoré en 1.1", icons::WARNING);
    let yaml = value_for_tests("a: ", "", "un", PASSWORD);
    let yaml = ignored(&yaml) + &yaml;
    for width in [LARGE, 852.0] {
        let mut bench = bench(width);
        bench.paste("Mot de passe", PASSWORD);
        for vault in [ignored(NAMED), yaml.clone()] {
            bench.paste_over("Chiffré", &vault);
            assert!(bench.shows("Déchiffré") || bench.shows("2 valeurs déchiffrées sur 2"));
            let warning = bench.harness.get_by_label(&text).rect();
            let erase = bench.harness.get_by_label("Effacer").rect();
            assert!(warning.right() < erase.left(), "{warning:?}");
        }
        for vault in [with_label(NAMED, "dev"), NAMED.to_owned()] {
            bench.paste_over("Chiffré", &vault);
            assert!(!bench.shows("Vault ID ignoré"));
        }
    }
}

// RG-509, RG-510 : aucune ligne n'est coupée. Dans une fenêtre large, un vault tient sans défiler, même si
// la colonne retenue était plus étroite.
#[test]
fn a_vault_is_never_wrapped() {
    for (width, fits) in [(LARGE, true), (852.0, false)] {
        let mut bench = bench(width);
        bench.harness.state_mut().columns = page::columns(&Default::default()).with_size(Some(100));
        for vault in [FILE, NAMED] {
            bench.paste_over("Chiffré", vault);
            assert_eq!(rows(&bench, vault), vault.split('\n').count());
        }
        // Le cadenas est au bout de la carte. Un champ qui défile en largeur la dépasse.
        let lock = "Modifiable. Cliquer pour passer en lecture seule. : Chiffré";
        let card = bench.harness.get_by_label(lock).rect().right();
        let field = bench.area("Chiffré").right();
        assert_eq!(field <= card + 1.0, fits, "{field} {card}");
    }
}

// RG-547 : un vault illisible n'a pas d'autre forme.
#[test]
fn an_unreadable_vault_has_no_other_form() {
    let mut bench = bench(LARGE);
    let is_disabled = |bench: &Bench| {
        let button = bench.harness.get_by_label(VALUE_FORM);
        button.accesskit_node().is_disabled()
    };
    assert!(!is_disabled(&bench));
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Chiffré", "faux");
    assert!(is_disabled(&bench));
}

// RG-548 : une page vide montre où écrire, des deux côtés.
#[test]
fn an_empty_page_has_line_numbers() {
    let bench = bench(LARGE);
    let shapes = &bench.harness.output().shapes;
    let is_number = |shape: &&_| matches!(shape, Shape::Text(text) if text.galley.text() == "1");
    let shapes = shapes.iter().map(|clipped| &clipped.shape);
    assert_eq!(shapes.filter(is_number).count(), 2);
}

// RG-509 : en lecture seule non plus, une ligne n'est pas coupée. Une ligne énorme n'est mise en page que là
// où elle se voit.
#[test]
fn a_locked_vault_is_never_wrapped() {
    const NUMBERS: [&str; 4] = ["1", "2", "3", "4"];
    /// Les textes dessinés à gauche de la séparation.
    fn lines(bench: &Bench) -> Vec<String> {
        let middle = bench.area("Clair").left();
        let shapes = &bench.harness.output().shapes;
        let texts = shapes.iter().filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.pos.x < middle => Some(text.galley.text().to_owned()),
            _ => None,
        });
        texts.collect()
    }
    let mut bench = bench(852.0);
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Chiffré", FILE);
    // RG-541 : la première ligne a sa couleur, modifiable ou non.
    let header = |bench: &Bench| {
        let shapes = &bench.harness.output().shapes;
        let mut colors = shapes.iter().filter_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text().starts_with("$ANSIBLE_VAULT") => {
                Some(text.galley.job.sections[0].format.color)
            }
            _ => None,
        });
        colors.next()
    };
    let expected = theme::vault(&bench.harness.ctx.global_style().visuals).header;
    assert_eq!(header(&bench), Some(expected));
    bench.click("Modifiable. Cliquer pour passer en lecture seule. : Chiffré");
    assert_eq!(header(&bench), Some(expected));
    let shown = lines(&bench);
    for line in FILE.lines() {
        assert!(shown.iter().any(|text| text == line), "{line}");
    }

    let big = value_for_tests("a: ", "", &"x".repeat(100_000), PASSWORD);
    bench.paste_over("Chiffré", &big);
    assert!(bench.tool().encrypted.is_locked());
    let digits = big.lines().nth(2).expect("digits").trim_start();
    let is_part = |text: &&String| text.len() > 50 && digits.contains(text.trim_start());
    let shown = lines(&bench);
    let parts: Vec<_> = shown.iter().filter(is_part).collect();
    assert!(parts.len() == 1 && parts[0].len() < 300, "{}", parts.len());
    // Quatre lignes, donc quatre numéros : rien n'est coupé.
    for number in NUMBERS {
        assert!(shown.iter().any(|text| text == number), "{number}");
    }
    assert!(!shown.iter().any(|text| text == "5"));
}

// RG-509 : sélectionner au-delà du bord fait défiler en largeur.
#[test]
fn selecting_beyond_the_edge_scrolls_sideways() {
    let mut bench = bench(852.0);
    bench.paste("Chiffré", NAMED);
    let start = bench.area("Chiffré");
    let from = start.left_top() + vec2(200.0, 50.0);
    let card = bench
        .harness
        .get_by_label("Modifiable. Cliquer pour passer en lecture seule. : Chiffré");
    let beyond = Pos2::new(card.rect().right() + 40.0, from.y);
    bench.harness.hover_at(from);
    bench.harness.event(Input::PointerButton {
        pos: from,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    bench.harness.step();
    bench.harness.hover_at(beyond);
    bench.harness.run_steps(10);
    assert!(bench.area("Chiffré").left() < start.left() - 50.0);
}
