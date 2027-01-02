//! La disposition et les couleurs (evol-0002 : RG-501 à RG-505, RG-543 à RG-545 ; evol-0023 : RG-715 à
//! RG-718, RG-738).

use eframe::egui::{Color32, Shape};

use super::*;

/// La couleur de chaque morceau de ce champ, dans l'ordre du texte.
fn colors(bench: &Bench, text: &str) -> Vec<(String, Color32)> {
    let mut found: Vec<(String, Color32)> = Vec::new();
    for row in bench.harness.rows_of(text) {
        for section in &row.job.sections {
            let range = section.byte_range.start.0..section.byte_range.end.0;
            let part = &row.job.text[range];
            match found.last_mut() {
                // La suite du même morceau, sur la rangée suivante.
                Some((whole, color)) if *color == section.format.color => whole.push_str(part),
                _ => found.push((part.to_owned(), section.format.color)),
            }
        }
    }
    assert!(!found.is_empty(), "a field");
    found
}

// RG-501 à RG-503 : le token au-dessus, sur toute la largeur, de une à trois lignes. Le contenu est à
// gauche, l'en-tête et la signature à droite.
#[test]
fn the_token_is_above_the_other_blocks() {
    let mut bench = Bench::new();
    // Le titre « Contenu » descend d'autant que le token grandit.
    let top = bench.title("Contenu").top();
    let line = bench.area("Token").height();
    let rows = |bench: &Bench| ((bench.title("Contenu").top() - top) / line).round() + 1.0;
    let long = "a".repeat(2000);
    for (text, wanted) in [("abc", 1.0), (&long[..150], 2.0), (&long, 3.0)] {
        bench.harness.state_mut().token.set(text.to_owned());
        bench.harness.run();
        assert_eq!(rows(&bench), wanted);
    }
    bench.paste_over("Token", &token_with(&big_json(2000)));
    assert_eq!(rows(&bench), 3.0);
    let [token, content, header, signature] =
        ["Token", "Contenu", "En-tête", "Signature"].map(|name| bench.area(name));
    assert!(bench.title("Token").bottom() < content.top().min(header.top()));
    assert!(content.right() < header.left() && header.bottom() < signature.top());
    assert!(token.left() <= content.left() && token.right() + 1.0 >= header.right());
    assert!(content.width() > header.width());
}

// RG-544
#[test]
fn the_token_can_be_enlarged() {
    let mut bench = Bench::new();
    bench.paste("Token", &token_with("{}"));
    let small = bench.area("Token");
    bench.click("Agrandir");
    assert!(bench.area("Token").height() > 300.0);
    assert!(!bench.shows("Contenu"));
    // Toujours modifiable, et la barre des états reste là.
    assert!(bench.harness.query_by_label("Effacer la page").is_some());
    let other = token_with(r#"{"a":12}"#);
    bench.paste_over("Token", &other);
    bench.harness.key_press(Key::Escape);
    bench.harness.run();
    assert_eq!(bench.area("Token").height(), small.height());
    assert!(bench.shows("Contenu"));
    assert_eq!(bench.tool().token.text(), other);
    bench.click("Agrandir");
    bench.click("Réduire (Échap)");
    assert!(bench.shows("Contenu"));
    assert_eq!(bench.tool().token.text(), other);
}

// RG-502 : un message agrandit la carte, il ne cache pas le token.
#[test]
fn a_message_never_hides_the_token() {
    let mut bench = Bench::new();
    // Mesuré avant : le champ défile ensuite jusqu'au curseur.
    let empty = bench.area("Token");
    bench.paste("Token", &"a".repeat(2000));
    let message = bench.harness.get_by_label_contains("trois parties").rect();
    let room = message.top() - empty.top();
    assert!(room >= 3.0 * empty.height(), "{empty:?} {message:?}");
    assert!(
        message.bottom() < bench.title("Contenu").top(),
        "{message:?}"
    );
}

// RG-543
#[test]
fn the_tab_key_follows_the_screen() {
    let mut bench = Bench::new();
    bench.paste("Token", &token_with("{}"));
    bench.focus("Token");
    let mut fields = vec![];
    for _ in 0..60 {
        let id = bench.harness.ctx.memory(|memory| memory.focused());
        let names = [
            (Id::unique("jwt_token"), "token"),
            (Id::unique("jwt_content"), "content"),
            (Id::unique("jwt_header"), "header"),
            (Id::unique("jwt_secret"), "signature"),
        ];
        let found = names.iter().find(|(field, _)| Some(*field) == id);
        if let Some((_, name)) = found
            && !fields.contains(name)
        {
            fields.push(*name);
        }
        bench.harness.key_press(Key::Tab);
        bench.harness.run();
    }
    assert_eq!(fields, ["token", "content", "header", "signature"]);
}

// RG-505, RG-506 : même au-delà de 250 Ko, en lecture seule ou modifiable. Le texte copié ne change pas.
#[test]
fn a_big_json_has_colors() {
    let mut bench = Bench::new();
    bench.paste("Token", &token_with(&big_json(LOCKED_SIZE)));
    let syntax = crate::ui::theme::syntax(&bench.harness.ctx.global_style().visuals);
    let keys = |bench: &Bench| {
        let shapes = &bench.harness.output().shapes;
        let mut found = shapes.iter().filter_map(|shape| match &shape.shape {
            Shape::Text(shape) => Some(&shape.galley.job.sections),
            _ => None,
        });
        found.any(|sections| {
            let mut sections = sections.iter();
            sections.any(|section| section.format.color == syntax.key)
        })
    };
    assert!(keys(&bench));
    let text = bench.tool().content.text().to_owned();
    assert_eq!(bench.copy("Copier : Contenu").as_ref(), Some(&text));
    bench.click(&format!("{LOCKED} : Contenu"));
    bench.settle();
    assert!(!bench.tool().content.is_locked() && keys(&bench));
}

// RG-504, RG-505
#[test]
fn the_token_and_the_json_have_colors() {
    let mut bench = Bench::new();
    let token = token_with(r#"{"a":12}"#);
    bench.paste("Token", &token);
    let visuals = bench.harness.ctx.global_style().visuals.clone();
    let [header, content_color] =
        [themes::HEADER, themes::CONTENT].map(|role| crate::ui::theme::tool_color(&visuals, role));
    let parts: Vec<_> = token.split('.').collect();
    let dot = (".".to_owned(), visuals.weak_text_color());
    let found = colors(&bench, &token);
    assert_eq!(found[0], (parts[0].to_owned(), header));
    assert_eq!(found[1], dot);
    assert_eq!(found[2], (parts[1].to_owned(), content_color));
    assert_eq!(found[3], dot);
    // Pareil en lecture seule, où chaque ligne est dessinée à part.
    bench.click(&format!("{UNLOCKED} : Token"));
    let shapes = &bench.harness.output().shapes;
    let rows = shapes.iter().filter_map(|shape| match &shape.shape {
        Shape::Text(shape) if token.contains(shape.galley.text()) => Some(&shape.galley.job),
        _ => None,
    });
    let painted: Vec<_> = rows
        .flat_map(|job| job.sections.iter().map(|section| section.format.color))
        .collect();
    assert!(painted.contains(&header) && painted.contains(&content_color));
    let content = bench.tool().content.text().to_owned();
    let found = colors(&bench, &content);
    let syntax = crate::ui::theme::syntax(&visuals);
    assert!(
        found.contains(&("\"a\"".to_owned(), syntax.key)),
        "{found:?}"
    );
    assert!(
        found.contains(&("12".to_owned(), syntax.number)),
        "{found:?}"
    );
}

/// Chaque élément commence après la fin du précédent, sur la même ligne.
fn assert_in_a_row(places: &[(String, Rect)]) {
    for pair in places.windows(2) {
        let [(first, before), (second, after)] = pair else {
            unreachable!("windows of two");
        };
        assert!(
            before.right() <= after.left() + 0.5,
            "{first} / {second}: {places:?}"
        );
        let gap = (before.center().y - after.center().y).abs();
        assert!(gap <= 3.0, "{first} / {second}: {gap}");
    }
}

// RG-715, RG-716 : à la taille minimale, les plus longs états ne recouvrent aucun bouton, panneau ouvert ou
// masqué, dans les deux langues.
#[test]
fn the_line_of_the_token_has_everything() {
    for language in Language::ALL {
        let texts = Texts::of(language);
        let worker = Worker::new(analysis::run);
        let mut bench = Bench::in_language(worker, &AppFolder::new(None), language);
        // Sans secret, et expiré : les deux états les plus longs.
        bench.paste(&texts.content, r#"{"exp":1}"#);
        for is_open in [true, false] {
            bench.harness.state_mut().settings.is_panel_open = is_open;
            bench.harness.run();
            let toggle = if is_open {
                &texts.hide_pages
            } else {
                &texts.show_pages
            };
            let place = |label: &str| {
                let node = bench.harness.get_by_label(label);
                (label.to_owned(), node.rect())
            };
            let states = [icons::SEAL_QUESTION, icons::CLOCK].map(|icon| {
                let mut nodes = bench.harness.query_all_by_label_contains(icon);
                let node = nodes.find(|node| node.accesskit_node().role() == Role::Label);
                (icon.to_owned(), node.expect("a state").rect())
            });
            let old = texts.old_tokens.replace("{count}", "0");
            let mut places = vec![
                place(toggle),
                ("title".to_owned(), bench.title(&texts.token)),
            ];
            places.extend(states);
            for label in [
                &old,
                &texts.original,
                &texts.copy_bearer,
                &format!("{} : {}", texts.fields().replace, texts.token),
                &format!("{} : {}", texts.fields().copy, texts.token),
                &format!("{} : {}", texts.fields().unlocked, texts.token),
                &texts.common().enlarge,
                &texts.clear,
            ] {
                places.push(place(label));
            }
            assert_in_a_row(&places);
            let last = places.last().expect("the eraser").1;
            assert!(last.right() <= 852.0, "{last:?}");
        }
    }
}

// RG-717 : la ligne du token est déjà là pendant l'ouverture d'une page, et ses états restent quand il est
// agrandi.
#[test]
fn the_line_of_the_token_is_always_there() {
    let tool = Bench::new().harness.into_tool();
    let window = crate::test_bench::WindowBuilder::new().build(tool, |ui, tool: &mut JwtTool| {
        let texts = Texts::of(Language::French);
        tool.show(ui, texts, 0, false, &mut Vec::new(), &mut Vec::new());
    });
    assert!(window.shows("Token") && window.shows("Ouverture…"));
    assert!(window.query_by_label("Masquer les pages").is_some());
    assert!(!window.shows("Contenu"));

    let mut bench = Bench::new();
    bench.paste("Token", &token_with("{}"));
    bench.click("Agrandir");
    assert!(bench.shows("Signature non vérifiée") && bench.shows("Sans expiration"));
}

// RG-738 : un numéro devant le token, même vide. Sa place est comptée : la carte montre toutes ses rangées.
#[test]
fn the_token_has_a_line_number() {
    let mut bench = Bench::new();
    let numbers = bench.painted();
    let numbers = numbers.iter().filter(|text| *text == "1").count();
    assert_eq!(numbers, 3);
    let top = bench.title("Contenu").top();
    let line = bench.area("Token").height();
    for length in 80..130 {
        let text = "a".repeat(length);
        bench.harness.state_mut().token.set(text.clone());
        bench.harness.run();
        let rows = bench.harness.rows_of(&text).len() as f32;
        let room = (bench.title("Contenu").top() - top) / line + 1.0;
        assert_eq!(room.round(), rows, "{length}");
    }
}

// RG-718 : tout sur la ligne de titre si la colonne est assez large, sinon les choix et les boutons dessous.
#[test]
fn the_signature_has_one_line_or_two() {
    for (width, is_one_line) in [(1500.0, true), (852.0, false)] {
        let mut bench = Bench::new();
        bench.harness.set_size(vec2(width, 700.0));
        bench.harness.run();
        let place = |label: &str| (label.to_owned(), bench.harness.get_by_label(label).rect());
        let title = ("title".to_owned(), bench.title("Signature"));
        let buttons = [
            "Afficher le secret",
            "Coller à la place du texte : Signature",
        ];
        let [eye, paste] = buttons.map(place);
        let copy = place("Copier : Signature");
        let [text, base64] = ["Texte", "Base64"].map(place);
        let algorithm = place("Algorithme");
        let field = bench.area("Signature");
        assert!(eye.1.bottom() <= field.top(), "{width}");
        let second = copy.1.right();
        if is_one_line {
            assert_in_a_row(&[title, text, base64, algorithm, eye, paste, copy]);
        } else {
            assert!(algorithm.1.bottom() <= text.1.top(), "{width}");
            assert_in_a_row(&[title, algorithm]);
            assert_in_a_row(&[text, base64, eye, paste, copy]);
        }
        assert!(second <= width, "{width}");
    }
    // Une clé n'a pas d'encodage.
    let mut bench = Bench::new();
    bench.paste("En-tête", r#"{"alg":"RS256"}"#);
    assert!(bench.harness.query_by_label("Base64").is_none());
}

// RG-543 : sur chaque ligne de titre, la touche Tab va de gauche à droite.
#[test]
fn the_tab_key_goes_from_left_to_right() {
    let mut bench = Bench::new();
    // Assez large pour que la signature tienne sur une ligne.
    bench.harness.set_size(vec2(1500.0, 700.0));
    bench.harness.run();
    bench.paste("Token", &token_with("{}"));
    for title in ["Token", "Contenu", "Signature"] {
        let y = bench.title(title).center().y;
        // Un bloc plus haut que sa ligne de titre n'en fait pas partie.
        assert!(bench.count_tab_stops_at(y) >= 4, "{title}");
    }
}

// RG-713, RG-714 : ce qui efface est rouge. Un cadenas fermé est plein et de la couleur
// des avertissements, ouvert il est gris.
#[test]
fn an_icon_is_colored_only_when_it_means_something() {
    let mut bench = Bench::new();
    bench.paste("Token", &token_with("{}"));
    let visuals = bench.harness.ctx.global_style().visuals.clone();
    bench.harness.remove_cursor();
    bench.harness.run();
    // La couleur d'un bouton est donnée à part, quand son texte n'en a pas.
    let color = |bench: &Bench, icon: &str| {
        let mut found = None;
        bench.each_shape(|shape| {
            if let Shape::Text(text) = shape
                && text.galley.text() == icon
            {
                // Le premier : celui du token, qui a un texte à copier.
                found.get_or_insert(text.fallback_color);
            }
        });
        found.expect("an icon")
    };
    assert_eq!(color(&bench, icons::ERASER), visuals.error_fg_color);
    for icon in [icons::COPY, icons::LOCK_SIMPLE_OPEN] {
        assert_eq!(color(&bench, icon), visuals.weak_text_color());
    }
    bench.click(&format!("{UNLOCKED} : Token"));
    bench.harness.remove_cursor();
    bench.harness.run();
    let mut families = Vec::new();
    bench.each_shape(|shape| {
        if let Shape::Text(text) = shape
            && text.galley.text() == icons::LOCK_SIMPLE
        {
            let format = &text.galley.job.sections[0].format;
            families.push((format.font_id.family.clone(), text.fallback_color));
        }
    });
    let filled = crate::ui::style::filled_icons();
    assert_eq!(families, [(filled, visuals.warn_fg_color)]);
}
