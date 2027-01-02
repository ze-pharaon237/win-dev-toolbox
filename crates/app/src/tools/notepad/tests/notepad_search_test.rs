//! Chercher dans la note, puis dans toutes (F-73).

use eframe::egui::Shape;

use super::{
    notepad_notes_test::{restart, with_notes},
    notepad_saving_test::seconds,
    *,
};

const ALT: Modifiers = Modifiers::ALT;

impl Bench {
    fn wait_for_search(&mut self) {
        self.harness.run_steps(2);
        self.wait(|tool| {
            tool.searches.in_note.waiting_for().is_none()
                && tool.searches.in_all.waiting_for().is_none()
        });
        self.harness.run_steps(3);
    }

    fn search(&mut self, text: &str) {
        self.shortcut(ALT, 'F');
        self.type_text(text);
        self.wait_for_search();
    }

    fn step(&mut self, modifiers: Modifiers) -> Place {
        self.press(modifiers, Key::Enter);
        self.wait_for_search();
        self.note().editing.selection().start()
    }

    /// Le nombre de résultats marqués à l'écran.
    fn marks(&self) -> usize {
        let visuals = self.harness.ctx.global_style().visuals.clone();
        let color = theme::tool_color(&visuals, themes::YELLOW_MARK);
        let shapes = &self.harness.output().shapes;
        let marks = shapes.iter().filter(|shape| match &shape.shape {
            Shape::Rect(rect) => rect.fill == color,
            _ => false,
        });
        marks.count()
    }

    fn search_everywhere(&mut self, text: &str) {
        self.click("Rechercher partout");
        self.type_text(text);
        self.wait_for_search();
    }

    /// Les noms du panneau, dans l'ordre.
    fn found_names(&self) -> Vec<String> {
        let tool = self.harness.state();
        let notes: Vec<_> = self.list().iter().map(|e| (e.id, &*e.name)).collect();
        let found = tool.searches.everywhere.filter(&notes).into_iter();
        found
            .map(|(id, _)| self.list().name(id).to_owned())
            .collect()
    }
}

// RG-364, RG-426 : compter, avancer, reculer et faire le tour, sans perdre le clavier.
#[test]
fn the_results_are_counted_and_visited() {
    let mut bench = Bench::of("Été un\ndeux été\nETE\n");
    bench.put_cursor(1, 0);
    bench.search("ete");
    assert!(bench.has("3 résultats"));
    assert_eq!(bench.marks(), 3);
    // À partir du curseur.
    for (modifiers, line, count) in [
        (Modifiers::NONE, 1, "2 / 3"),
        (Modifiers::NONE, 2, "3 / 3"),
        (Modifiers::NONE, 0, "1 / 3"),
        (Modifiers::SHIFT, 2, "3 / 3"),
        (Modifiers::SHIFT, 1, "2 / 3"),
    ] {
        assert_eq!(bench.step(modifiers).line, line);
        assert!(bench.has(count), "{count}");
    }
    assert_eq!(bench.selected(), "été");
    bench.type_text("x");
    bench.wait_for_search();
    assert!(bench.has("0 résultat"));
    assert_eq!(bench.text(), "Été un\ndeux été\nETE");
    // `Échap` ferme, et le clavier revient à la note.
    bench.press(Modifiers::NONE, Key::Escape);
    assert!(!bench.has("0 résultat"));
    assert_eq!(bench.marks(), 0);
    bench.type_text("X");
    assert_eq!(bench.text(), "Été un\ndeux X\nETE");
}

// RG-426 : le texte sélectionné est cherché tout de suite, et la recherche suit la note.
#[test]
fn the_selected_text_is_searched() {
    let mut bench = Bench::of("mot un\nmot\n");
    bench.note().editing.select_word(Place::new(0, 1));
    bench.shortcut(ALT, 'F');
    bench.wait_for_search();
    assert!(bench.has("1 / 2"));
    let place = bench.row(1, 100.0);
    bench.click_at(place);
    bench.type_text(" mot");
    bench.wait_for_search();
    assert!(bench.has("3 résultats"));
}

// RG-344, RG-364 : un accordéon replié, puis la fin d'un long bloc de code.
#[test]
fn a_hidden_result_is_opened() {
    let code = "ligne\n".repeat(30);
    let body = format!("<details><summary>a</summary>\nle mot\n</details>\n```\n{code}mot\n```\n");
    let mut bench = Bench::of(&body);
    bench.search("mot");
    assert!(bench.has("2 résultats"));
    assert!(!bench.shown().contains(&"le mot".to_owned()));
    assert_eq!(bench.step(Modifiers::NONE), Place::new(1, 3));
    assert!(bench.shown().contains(&"le mot".to_owned()));
    assert_eq!(bench.step(Modifiers::NONE).line, 32);
    assert!(bench.shown().contains(&"mot".to_owned()));
}

// RG-427 : d'abord les noms, puis le contenu. Un clic ouvre la note au premier résultat.
#[test]
fn every_note_is_searched() {
    let folder = TestFolder::new();
    let mut bench = with_notes(&folder, &["rien", "", "autre", "mot"]);
    bench.settle();
    // La deuxième contient deux fois le mot. La quatrième va à la corbeille.
    bench.choose(bench.note_row("Note 4"), "Supprimer");
    let place = bench.note_row("Note 2");
    bench.click_at(place);
    bench.settle();
    bench.paste("un\nle mot ici, Mot");
    bench.choose(bench.note_row("Note 3"), "Renommer");
    bench.press(CTRL, Key::A);
    bench.type_text("mots");
    bench.press(Modifiers::NONE, Key::Enter);
    // Rouverte : une partie des notes n'est plus en mémoire.
    let mut bench = restart(bench, &folder);
    bench.search_everywhere("MOT");
    assert_eq!(bench.found_names(), ["mots", "Note 2"]);
    assert!(bench.has("Note 2 : 2 résultats"));
    let place = bench.note_row("Note 2");
    bench.click_at(place);
    bench.settle();
    bench.wait_for_search();
    assert_eq!(bench.shown_name().as_deref(), Some("Note 2"));
    assert_eq!(bench.selected(), "mot");
    assert!(bench.has("1 / 2"));

    // `Échap` dans le champ rend toute la liste.
    bench.click("Rechercher partout");
    bench.press(Modifiers::NONE, Key::Escape);
    bench.wait_for_search();
    assert_eq!(bench.found_names().len(), 3);
    bench.search_everywhere("introuvable");
    assert!(bench.has("Aucune note ne contient ce texte."));
}

// RG-360, RG-365 : une recherche très lente. L'interface répond, et la dernière demande l'emporte.
#[test]
fn a_slow_search_never_blocks() {
    let is_blocked = Arc::new(AtomicBool::new(false));
    let blocked = Arc::clone(&is_blocked);
    let pause = move || {
        while blocked.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(1));
        }
    };
    let mut bench = Bench::with(&AppFolder::new(None), Language::French, Arc::new(pause));
    bench.click("Nouvelle note");
    bench.type_text("un mot");
    is_blocked.store(true, Ordering::Relaxed);
    bench.shortcut(ALT, 'F');
    bench.type_text("un");
    assert!(bench.has("Recherche…"));
    bench.press(CTRL, Key::A);
    bench.type_text("mot");
    let place = bench.row(0, 100.0);
    bench.click_at(place);
    bench.type_text("s mot");
    assert_eq!(bench.text(), "un mots mot");
    bench.harness.run_steps(seconds(1.0));
    is_blocked.store(false, Ordering::Relaxed);
    bench.wait_for_search();
    assert!(bench.has("2 résultats"));
}

// RG-674 : un résultat caché par le défilement d'un bloc. Le bloc défile, sans s'ouvrir.
#[test]
fn a_result_hidden_in_a_block_is_shown() {
    let code: String = (1..=60).map(|line| format!("code {line};\n")).collect();
    let mut bench = Bench::of(&format!("avant\n```lines=5\n{code}```\nfin\n"));
    bench.search("code 42;");
    assert_eq!(bench.step(Modifiers::NONE), Place::new(42, 0));
    bench.harness.run_steps(3);
    assert!(bench.shown().contains(&"code 42;".to_owned()) && bench.marks() == 1);
    assert!(bench.has("Tout afficher (60 lignes)") && bench.shown().contains(&"avant".to_owned()));
}

// RG-699 : à la taille minimale, avec le nombre le plus long, tout tient dans l'ordre de l'écran.
#[test]
fn the_search_bar_fits_in_the_smallest_window() {
    let mut bench = Bench::of(&"a\n".repeat(10_001));
    bench.search("a");
    let field = bench.harness.get_by_role(Role::SearchInput).rect();
    let count = bench.rect("10\u{a0}000+ résultats");
    let buttons = [
        "Résultat précédent (Maj + Entrée)",
        "Résultat suivant (Entrée)",
        "Fermer la recherche (Échap)",
    ]
    .map(|name| bench.rect(name));
    assert!(field.width() > 100.0, "{field:?}");
    let mut right = f32::NEG_INFINITY;
    for place in [field, count].into_iter().chain(buttons) {
        assert!(place.left() >= right, "{place:?} {right}");
        right = place.right();
    }
    assert!(right <= bench.harness.ctx.content_rect().right());
}

// RG-740 : la barre est posée sur la note, qui ne bouge pas quand elle s'ouvre ou se ferme.
#[test]
fn the_search_bar_floats_over_the_note() {
    let mut bench = Bench::of(&"une ligne assez longue, mot\n".repeat(80));
    let note = bench.rect("Note");
    bench.search("mot");
    assert_eq!(bench.rect("Note"), note);
    let close = bench.rect("Fermer la recherche (Échap)");
    assert!(note.contains_rect(close));
    // Un clic sur le nombre de résultats ne va pas dans le texte dessous.
    let before = bench.note().editing.selection();
    let count = bench.rect("80 résultats").center();
    bench.click_at(count);
    assert_eq!(bench.note().editing.selection(), before);
}

// RG-740 : en remontant, le résultat atteint n'est jamais caché sous la barre.
#[test]
fn a_result_is_never_under_the_search_bar() {
    let text: String = (0..80).map(|line| format!("mot {line}\n")).collect();
    let mut bench = Bench::of(&text);
    bench.search("mot");
    // Le dernier, puis tous les autres de bas en haut.
    let mut seen = 0;
    for line in (0..80).rev() {
        assert_eq!(bench.step(Modifiers::SHIFT).line, line);
        // Au début de la note, il n'y a plus rien à faire défiler.
        if bench.note().editor.top_line() == 0 {
            break;
        }
        seen += 1;
        let bar = bench.rect("Fermer la recherche (Échap)");
        let (wanted, mut top) = (format!("mot {line}"), None);
        bench.harness.each_shape(|shape| {
            if let Shape::Text(text) = shape
                && text.galley.text() == wanted
            {
                top = Some(text.pos.y);
            }
        });
        let top = top.expect("the result is on screen");
        assert!(top >= bar.bottom(), "{line}: {top} {bar:?}");
    }
    assert!(seen > 50, "{seen}");
}
