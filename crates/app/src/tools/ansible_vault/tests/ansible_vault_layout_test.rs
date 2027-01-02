//! La disposition de la page (evol-0003).

use super::*;

const LARGE: f32 = 1400.0;

fn bench(width: f32) -> Bench {
    let mut bench = Bench::new();
    bench.harness.set_size(vec2(width, 600.0));
    bench.harness.run();
    bench
}

// RG-719, RG-734 : une ligne si tout tient, sinon les états, puis le mot de passe. Dans l'ordre : l'état, le
// mot de passe, l'œil, l'étiquette et « Effacer ».
#[test]
fn the_bar_has_one_line_or_two() {
    for (width, is_ignored, is_one_line) in [
        (LARGE, false, true),
        (LARGE, true, true),
        (852.0, false, true),
        (852.0, true, false),
    ] {
        let mut bench = bench(width);
        bench.paste("Mot de passe", PASSWORD);
        let mut vault = with_label(NAMED, "dev");
        if is_ignored {
            vault = vault.replace(";1.2;", ";1.1;");
        }
        bench.paste("Chiffré", &vault);
        let case = format!("{width} {is_ignored}");
        let password = bench.area("Mot de passe");
        let place = |label: &str| bench.harness.get_by_label(label).rect();
        let state = place(&format!("{} Déchiffré", icons::LOCK_OPEN));
        let (eye, erase) = (place("Afficher le mot de passe"), place("Effacer"));
        let is_beside = |area: Rect| password.y_range().contains(area.center().y);
        assert_eq!(is_beside(state), is_one_line, "{case}");
        assert!(is_beside(eye) && is_beside(erase), "{case}");
        assert!(
            password.right() <= eye.left() && eye.right() <= erase.left(),
            "{case}"
        );
        assert!(password.width() > 150.0 && erase.right() <= width, "{case}");
        if !is_ignored {
            let label = place("Vault ID dev");
            assert!(is_beside(label) && eye.right() <= label.left(), "{case}");
            assert!(label.right() <= erase.left(), "{case}");
        }
    }
}

// RG-734 : les deux états les plus longs ensemble, dans les deux langues. Aucun n'est coupé ni recouvert.
#[test]
fn the_longest_states_fit_in_both_languages() {
    for language in Language::ALL {
        let texts = Texts::of(language);
        for width in [LARGE, 852.0] {
            let mut bench = Bench::with(linked::run, &AppFolder::new(None), language);
            bench.harness.set_size(vec2(width, 600.0));
            bench.harness.run();
            let vault = with_label(NAMED, "dev").replace(";1.2;", ";1.1;");
            bench.paste(&texts.encrypted, &vault);
            let place = |label: &str| bench.harness.get_by_label(label).rect();
            let state = place(&format!("{} {}", icons::PASSWORD, texts.missing_password));
            let warning = place(&format!("{} {}", icons::WARNING, texts.ignored_vault_id));
            let case = format!("{language:?} {width}: {state:?} {warning:?}");
            assert!(state.right() <= warning.left(), "{case}");
            assert!(warning.right() <= width, "{case}");
            let password = bench.area(&texts.password);
            let is_beside = password.y_range().contains(warning.center().y);
            assert!(!is_beside || warning.right() <= password.left(), "{case}");
            assert!(password.width() > 150.0, "{case}");
            for text in [&texts.missing_password, &texts.ignored_vault_id] {
                assert!(bench.shows(text), "{case}");
            }
        }
    }
}

// RG-543 : la touche Tab suit la barre de gauche à droite.
#[test]
fn the_tab_key_follows_the_bar() {
    let mut bench = bench(LARGE);
    bench.paste("Mot de passe", PASSWORD);
    bench.paste("Chiffré", &with_label(NAMED, "dev"));
    for y in [
        bench.area("Mot de passe").center().y,
        bench.area("Nom").center().y,
    ] {
        assert!(bench.count_tab_stops_at(y) >= 3);
    }
}

// RG-735 : trois champs par ligne, ou deux dans une petite fenêtre. Au-delà de trois lignes, ils défilent, et
// les blocs gardent leur place.
#[test]
fn the_passwords_are_side_by_side() {
    let text = |count: usize| {
        let values = (0..count).map(|index| {
            let (key, label) = (format!("k{index}: "), format!("id{index}"));
            value_for_tests(&key, &label, "x", PASSWORD)
        });
        values.collect::<String>()
    };
    for (width, columns) in [(LARGE, 3), (852.0, 2)] {
        let mut bench = bench(width);
        bench.paste("Chiffré", &text(4));
        let areas: Vec<_> = (0..4)
            .map(|index| bench.area(&format!("id{index} (1)")))
            .collect();
        for (index, area) in areas.iter().enumerate() {
            let is_first_line = area.top() == areas[0].top();
            assert_eq!(is_first_line, index < columns, "{width} {index}");
            assert!(
                area.width() > 80.0 && area.right() <= width,
                "{width} {area:?}"
            );
        }
        bench.paste_over("Chiffré", &text(12));
        let block = bench.area("Chiffré");
        assert!(block.top() < 300.0 && block.height() > 150.0, "{block:?}");
    }
}

// RG-736 : ce que chaque mot de passe ouvre, sans cliquer.
#[test]
fn each_password_says_what_it_opens() {
    let mut bench = bench(LARGE);
    let text = value_for_tests("a: ", "dev", "un", PASSWORD)
        + &value_for_tests("b: ", "dev", "deux", PASSWORD)
        + &value_for_tests("c: ", "prod", "trois", "autre")
        + &value_for_tests("d: ", "test", "quatre", PASSWORD)
        + &value_for_tests("e: ", "test", "cinq", "autre");
    bench.paste("Chiffré", &text);
    let beside = |bench: &Bench, field: &str, state: &str| {
        let area = bench.area(field);
        let mut nodes = bench.harness.query_all_by_label(state);
        nodes.any(|node| {
            let at = node.rect().center();
            area.y_range().contains(at.y) && at.x > area.right() && at.x < area.right() + 40.0
        })
    };
    for field in ["dev (2)", "prod (1)", "test (2)"] {
        assert!(beside(&bench, field, "Mot de passe manquant"), "{field}");
    }
    bench.paste("dev (2)", PASSWORD);
    bench.paste("prod (1)", "faux");
    bench.paste("test (2)", PASSWORD);
    assert!(beside(&bench, "dev (2)", "2 valeurs déchiffrées sur 2"));
    assert!(beside(&bench, "test (2)", "1 valeur déchiffrée sur 2"));
    let wrong = "Mot de passe incorrect, ou vault modifié.";
    assert!(beside(&bench, "prod (1)", wrong));
    assert!(bench.shows("prod : ce mot de passe n'ouvre aucune valeur."));
    assert!(!bench.shows("dev : ce mot de passe n'ouvre"));
}

// RG-720, RG-721 : le nom est sur la ligne de titre, seulement avec « YAML », et rétrécit si la place manque.
#[test]
fn the_name_is_beside_its_form() {
    for width in [LARGE, 852.0] {
        let mut bench = bench(width);
        let form = bench.harness.get_by_label(VALUE_FORM).rect();
        let name = bench.area("Nom");
        let paste = "Coller à la place du texte : Chiffré";
        let paste = bench.harness.get_by_label(paste).rect();
        assert!(name.y_range().contains(form.center().y), "{width}");
        assert!(
            form.right() <= name.left() && name.right() <= paste.left(),
            "{width}"
        );
        bench.click(FILE_FORM);
        assert!(!bench.shows("Nom"), "{width}");
        bench.click(VALUE_FORM);
        assert!(bench.shows("Nom"), "{width}");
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
    for (labels, shown) in [(["", ""], None), (["dev", "dev"], Some("Vault ID dev"))] {
        bench.paste_over("Chiffré", &two(labels[0], labels[1]));
        bench.paste("Mot de passe", PASSWORD);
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
    bench.paste("Mot de passe", PASSWORD);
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
    let yaml = ignored(&yaml).repeat(2);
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
            let rows = bench.harness.rows_of(vault);
            let rows: Vec<_> = rows.iter().map(|row| row.text()).collect();
            assert_eq!(rows, vault.lines().collect::<Vec<_>>());
        }
        // Le cadenas est au bout de la carte. Un champ qui défile en largeur la dépasse.
        let lock = "Modifiable. Cliquer pour passer en lecture seule. : Chiffré";
        let card = bench.harness.get_by_label(lock).rect().right();
        let field = bench.area("Chiffré").right();
        assert_eq!(field <= card + 1.0, fits, "{field} {card}");
    }
}

// RG-720 : un vault illisible n'a pas d'autre forme.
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
    let expected = theme::tool_color(&bench.harness.ctx.global_style().visuals, themes::HEADER);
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
