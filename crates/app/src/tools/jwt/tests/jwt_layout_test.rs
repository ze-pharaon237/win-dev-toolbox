//! La disposition et les couleurs (evol-0002 : RG-501 à RG-505, RG-543 à RG-545).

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
