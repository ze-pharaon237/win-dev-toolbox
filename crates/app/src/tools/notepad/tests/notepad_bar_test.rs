//! La barre du haut, les numéros de ligne et la barre du bas (evol-0008, RG-568 à RG-573, RG-581 à RG-589,
//! RG-592).

use super::{
    notepad_notes_test::with_notes,
    notepad_saving_test::{reopen, seconds},
    *,
};

/// Autour de l'outil, dans le banc d'essai.
const AROUND: f32 = 16.0;
/// La place de l'outil quand la fenêtre fait 900, 1 000 et 1 250 pixels de large (RG-04, RG-587).
const WIDTHS: [f32; 3] = [876.0, 976.0, 1226.0];

/// Tous les boutons de la barre, de gauche à droite.
fn names(texts: &Texts, is_hidden: bool, has_save: bool) -> Vec<String> {
    let toggle = if is_hidden {
        &texts.show_notes
    } else {
        &texts.hide_notes
    };
    let mut names: Vec<String> = [
        toggle,
        &texts.new_note_help,
        &texts.open_help,
        &texts.today,
        &texts.other_day,
        &texts.sort_days,
        &format!("{} : {}", texts.size, texts.size_normal),
        &texts.bold,
        &texts.italic,
        &texts.underline,
        &texts.strike,
        &texts.code,
        &texts.link,
        &texts.choose_color,
        &texts.choose_highlight,
        &texts.accordion,
        &texts.task,
        &texts.bullet,
        &texts.quote,
        &texts.code_block,
        &texts.choose_language,
    ]
    .map(String::from)
    .into();
    if has_save {
        names.push(texts.common().save.clone());
    }
    names.extend(
        [
            &texts.show_source,
            &texts.search,
            &texts.export,
            &texts.help,
            &texts.to_do(0),
        ]
        .map(String::from),
    );
    names
}

impl Bench {
    fn widen(&mut self, width: f32) {
        self.harness.set_size(vec2(width + AROUND, 532.0));
        self.harness.run_steps(8);
    }

    /// La barre du bas, à droite.
    fn count(&self) -> Option<String> {
        let texts = self.harness.painted().into_iter();
        texts
            .filter(|text| text.contains("caractère"))
            .find(|text| !text.contains("Écrire"))
    }

    /// Les numéros dessinés entre ces deux abscisses, depuis le bord gauche de la note.
    fn numbers_between(&self, from: f32, to: f32) -> Vec<usize> {
        let editor = self.editor();
        let mut numbers = Vec::new();
        self.harness.each_shape(|shape| {
            if let Shape::Text(text) = shape
                && let Ok(number) = text.galley.text().parse()
                && let x = text.visual_bounding_rect().right() - editor.left()
                && (from..to).contains(&x)
                && editor.y_range().contains(text.pos.y)
            {
                numbers.push(number);
            }
        });
        numbers
    }

    pub(super) fn margin_numbers(&self) -> Vec<usize> {
        self.numbers_between(0.0, 30.0)
    }
}

// RG-569 à RG-572, RG-392 : dans les deux langues, avec et sans « Enregistrer », liste masquée ou non. Une
// seule ligne, aucun bouton sur un autre, et rien ne dépasse.
#[test]
fn the_bar_fits_on_one_line() {
    for language in [Language::French, Language::English] {
        let texts = Texts::of(language);
        for has_save in [false, true] {
            let folder = TestFolder::new();
            let mut bench = Bench::with(&folder.app_folder(), language, Arc::new(|| {}));
            bench.harness.state_mut().settings.saves_notes = !has_save;
            bench.click(&texts.new_note_help);
            bench.type_text("un");
            // Du plus large au plus étroit, puis dans l'autre sens.
            for (step, width) in WIDTHS.iter().rev().chain(&WIDTHS).enumerate() {
                bench.widen(*width);
                let is_hidden = step % 2 == 1;
                if is_hidden != bench.harness.state().panel.is_hidden {
                    let toggle = if is_hidden {
                        &texts.hide_notes
                    } else {
                        &texts.show_notes
                    };
                    bench.click(toggle);
                }
                let names = names(texts, is_hidden, has_save);
                let places: Vec<_> = names.iter().map(|name| bench.rect(name)).collect();
                for (at, pair) in places.windows(2).enumerate() {
                    let which = format!("{width} {}", names[at + 1]);
                    assert!(pair[0].right() <= pair[1].left() + 0.6, "{which}");
                    assert!(
                        (pair[0].center().y - pair[1].center().y).abs() < 1.0,
                        "{which}"
                    );
                }
                let last = places.last().expect("a button");
                assert!(last.right() <= width + AROUND / 2.0 + 0.6, "{width}");
                assert!(
                    places
                        .iter()
                        .all(|place| place.bottom() < bench.editor().top())
                );
            }
        }
    }
}

// RG-572 : ce qui reste après une fenêtre étroite reprend sa place, et « Enregistrer » aussi.
#[test]
fn the_bar_widens_again() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    bench.widen(1226.0);
    let whole = bench.rect("0 à faire").width();
    bench.harness.state_mut().settings.saves_notes = false;
    bench.type_text("!");
    bench.widen(876.0);
    let short = bench.rect("0 à faire").width();
    assert!(short < whole);
    // Trop étroite : une seule suite de boutons, qui passe à la ligne sans rien cacher.
    bench.widen(600.0);
    let texts = Texts::of(Language::French);
    let places: Vec<_> = names(texts, false, true)
        .iter()
        .map(|name| bench.rect(name))
        .collect();
    for (at, place) in places.iter().enumerate() {
        assert!(place.right() <= 600.0 + AROUND);
        let others = &places[at + 1..];
        assert!(
            others
                .iter()
                .all(|other| !place.shrink(1.0).intersects(*other))
        );
    }
    bench.widen(1226.0);
    assert_eq!(bench.rect("0 à faire").width(), whole);
}

// RG-573 : la barre reste en place. Ce qui n'a pas de sens est grisé.
#[test]
fn the_bar_stays_without_a_note() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    let place = bench.rect("Gras");
    let is_kept = |bench: &Bench| bench.rect("Gras") == place && bench.is_grey("Gras");
    assert!(!bench.is_grey("Gras"));
    bench.click("0 à faire");
    assert!(is_kept(&bench) && bench.is_grey("Aujourd'hui") && bench.is_grey("Exporter"));
    bench.click("0 à faire");
    bench.click("Afficher le code source");
    assert!(is_kept(&bench));
    bench.click("Revenir à la mise en forme");
    bench.click_trash();
    assert!(is_kept(&bench) && !bench.is_grey("Nouvelle note"));
    bench.click_trash();
    assert!(!bench.is_grey("Gras"));
    bench.click("Fermer : Note 1");
    bench.settle();
    assert!(is_kept(&bench) && !bench.is_grey("Ouvrir un fichier .md, .txt ou .ngbmd"));
}

// RG-588 : la même largeur sans la souris, sur une zone, sur l'autre, menu ouvert, et actif.
#[test]
fn a_button_with_a_menu_keeps_its_width() {
    let mut bench = Bench::new("un deux");
    let texts = Texts::of(Language::French);
    let pairs = [
        ("Aujourd'hui", &*texts.other_day),
        ("Couleur : Rouge", &*texts.choose_color),
        ("Surlignage : Jaune", &*texts.choose_highlight),
        ("Bloc de code", &*texts.choose_language),
    ];
    let whole = |bench: &Bench| pairs.map(|(main, arrow)| [bench.rect(main), bench.rect(arrow)]);
    bench.harness.hover_at(pos2(400.0, 400.0));
    bench.harness.run_steps(4);
    let before = whole(&bench);
    for (at, [main, arrow]) in before.into_iter().enumerate() {
        assert_eq!(main.right(), arrow.left());
        for place in [main, arrow] {
            bench.harness.hover_at(place.center());
            bench.harness.run_steps(4);
            assert_eq!(whole(&bench), before, "{}", pairs[at].0);
        }
        bench.click_at(arrow.center());
        assert_eq!(whole(&bench), before, "{}", pairs[at].0);
        bench.press(Modifiers::NONE, Key::Escape);
    }
    // Le gras et le surlignage actifs ne décalent rien non plus.
    let bold = bench.rect("Gras");
    bench.press(CTRL, Key::A);
    bench.click("Gras");
    bench.click("Surlignage : Jaune");
    assert_eq!((bench.rect("Gras"), whole(&bench)), (bold, before));
}

// RG-581 : un numéro par ligne, même coupée ou cachée. Copier ne les prend pas.
#[test]
fn a_note_has_line_numbers() {
    let long = "mot ".repeat(100);
    let body =
        format!("un\n{long}\n<details><summary>titre</summary>\n\ndedans\n\n</details>\n\nfin\n");
    let mut bench = Bench::of(&body);
    assert_eq!(bench.margin_numbers(), [1, 2, 3, 7, 8]);
    bench.click("Déplier : titre");
    assert_eq!(bench.margin_numbers(), [1, 2, 3, 4, 5, 6, 7, 8]);
    bench.press(CTRL, Key::A);
    let copied = bench.copied_by(Input::Copy).expect("a text");
    assert!(copied.starts_with("un\nmot") && copied.ends_with("fin"));
}

// RG-583 : ceux d'un bloc de code partent de 1, même au milieu d'un long bloc, et dans un bloc agrandi.
#[test]
fn a_block_has_its_own_numbers() {
    let code = "code\n".repeat(60);
    let mut bench = Bench::of(&format!("un\n```java\n{code}```\nfin\n"));
    let block = |bench: &Bench| bench.numbers_between(31.0, 80.0);
    let (margin, inside) = (bench.margin_numbers(), block(&bench));
    assert_eq!((margin[0], margin[1], inside[0]), (1, 2, 1));
    assert!(
        inside
            .iter()
            .zip(&margin[1..])
            .all(|(inside, line)| inside + 1 == *line)
    );
    bench.click("Agrandir");
    let at = bench.editor().center();
    bench.scroll(at, -400.0);
    let numbers = bench.numbers_between(0.0, 60.0);
    assert!(numbers[0] > 1 && numbers.is_sorted());
    bench.scroll(at, -9000.0);
    assert_eq!(bench.numbers_between(0.0, 60.0).last(), Some(&60));
}

// RG-581 : aussi dans un `.txt` modifié sur place.
#[test]
fn a_text_file_has_line_numbers() {
    use super::notepad_open_test::{IN_PLACE, outside};
    let (folder, elsewhere) = (TestFolder::new(), TestFolder::new());
    let mut bench = reopen(&folder);
    bench.open_as(&outside(&elsewhere, "a.txt", "un\ndeux\n"), IN_PLACE);
    assert_eq!(bench.margin_numbers(), [1, 2, 3]);
}

// RG-586 : une fois la sélection arrêtée. Elle est comptée comme la note, sans les retours à la ligne.
#[test]
fn the_selection_is_counted_once_still() {
    let mut bench = Bench::new("été\nun mot");
    assert_eq!(bench.count().as_deref(), Some("9 caractères"));
    bench.press(Modifiers::SHIFT, Key::ArrowRight);
    assert_eq!(bench.count().as_deref(), Some("9 caractères"));
    bench.harness.run_steps(seconds(0.5));
    let one = "1 sélectionné sur 9 caractères";
    assert_eq!(bench.count().as_deref(), Some(one));
    // Elle bouge encore : rien n'est compté.
    for _ in 0..4 {
        bench.press(Modifiers::SHIFT, Key::ArrowRight);
        assert_eq!(bench.count().as_deref(), Some("9 caractères"));
    }
    bench.harness.run_steps(seconds(0.5));
    let many = "4 sélectionnés sur 9 caractères";
    assert_eq!(bench.count().as_deref(), Some(many));
    // Dans le source et la vue des tâches, ce n'est plus la même sélection.
    bench.click("0 à faire");
    bench.harness.run_steps(seconds(0.5));
    assert_eq!(bench.count().as_deref(), Some("9 caractères"));
    bench.press(Modifiers::NONE, Key::Escape);
    bench.press(Modifiers::NONE, Key::ArrowRight);
    bench.harness.run_steps(seconds(0.5));
    assert_eq!(bench.count().as_deref(), Some("9 caractères"));
}

// RG-587 : liste masquée, le nom de la note est dans la barre du bas. Elle ne fait jamais défiler la page.
#[test]
fn the_state_bar_names_the_note() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["un"]);
    let is_named = |bench: &Bench| bench.harness.painted().iter().any(|text| text == "Note 1");
    bench.click("Toutes");
    bench.click("Ouvertes");
    assert!(!is_named(&bench));
    bench.click("Masquer les notes");
    assert!(is_named(&bench));
    let bottom = bench.editor().bottom();
    let place = bench.editor().center();
    bench.scroll(place, -500.0);
    assert_eq!(bench.editor().bottom(), bottom);
}

// RG-678, RG-684 : le titre d'un jour est un vrai H3, et « Normal » le rend comme les autres.
#[test]
fn a_day_has_a_larger_title() {
    let height = |bench: &Bench, title: &str| {
        let mut found = None;
        bench.harness.each_shape(|shape| {
            if let Shape::Text(text) = shape
                && text.galley.text().starts_with(title)
            {
                found = Some(text.galley.size().y);
            }
        });
        found.expect("a painted title")
    };
    let mut bench = Bench::of("<s:h3>modèle</s>\n>> titre\n");
    let (h3, normal) = (height(&bench, "modèle"), height(&bench, ">> titre"));
    assert!(h3 > normal);
    bench.press(CTRL, Key::End);
    bench.harness.state_mut().today =
        Arc::new(|| NaiveDate::from_ymd_opt(2027, 1, 1).expect("a valid date"));
    bench.click("Aujourd'hui");
    assert_eq!(height(&bench, "Vendredi 1er janvier 2027"), h3);
    assert!(bench.body().contains("<s:h3>Vendredi"));
    let title = bench.cursor().line - 1;
    bench.note().editing.select_line(title);
    bench.note().editing.put(Formatting::Size(Size::Normal));
    bench.harness.run_steps(3);
    assert_eq!(height(&bench, "Vendredi 1er janvier 2027"), normal);
}

// RG-572, RG-784 : dans la plus petite fenêtre, tous les boutons sont encore sur une seule ligne.
#[test]
fn the_bar_keeps_one_line_in_the_smallest_window() {
    for text in ["", "- [ ] un", &"- [ ] un\n".repeat(12)] {
        let bench = Bench::of(text);
        let top = |name: &str| bench.harness.get_by_label(name).rect().center().y;
        for name in ["Ranger les jours", "Gras", "Exporter", "Aide"] {
            assert!((top(name) - top("Nouvelle note")).abs() < 2.0, "{name}");
        }
        // La dernière partie est toujours à droite : les boutons ne sont pas devenus une seule suite.
        let help = bench.harness.get_by_label("Aide").rect();
        assert!(help.right() > bench.editor().right() - 150.0);
    }
}
