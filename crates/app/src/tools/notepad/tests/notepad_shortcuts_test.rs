//! Les raccourcis de la barre et leurs menus (F-79).

use super::{
    domain::shortcuts::{HeldKey, Shortcut},
    *,
};

const ALT: Modifiers = Modifiers::ALT;

impl Bench {
    /// Windows envoie aussi la lettre comme un texte.
    pub(super) fn shortcut(&mut self, modifiers: Modifiers, letter: char) {
        let key = Key::from_name(&letter.to_string()).expect("a letter");
        let press = |pressed| Input::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        // Dans la même image, comme avec un vrai clavier.
        let events = &mut self.harness.input_mut().events;
        events.push(press(true));
        if !modifiers.ctrl {
            events.push(Input::Text(letter.to_lowercase().to_string()));
        }
        self.harness.run_steps(1);
        self.harness.event(press(false));
        self.harness.run_steps(3);
    }

    /// Tient une touche pendant ce temps, en secondes. Windows annonce aussi la touche elle-même, et la
    /// répète tant qu'elle est tenue.
    fn hold(&mut self, modifiers: Modifiers, time: f32) {
        self.harness.event(Input::ModifiersChanged(modifiers));
        let keys = [
            (modifiers.ctrl, Key::ControlLeft),
            (modifiers.alt, Key::AltLeft),
            (modifiers.shift, Key::ShiftLeft),
        ];
        for _ in 0..(time / STEP) as usize {
            for (is_held, key) in keys {
                if is_held {
                    self.harness.event(Input::Key {
                        key,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers,
                    });
                }
            }
            self.harness.run_steps(1);
        }
    }

    fn are_letters_shown(&self) -> bool {
        self.harness.state().keys.is_shown()
    }
}

/// Ce que chaque raccourci fait d'une ligne « mot », sélectionnée. Vide pour un menu.
fn effect(shortcut: Shortcut) -> &'static str {
    match shortcut {
        Shortcut::Bold => "**mot**\n",
        Shortcut::Italic => "*mot*\n",
        Shortcut::Underline => "<u>mot</u>\n",
        Shortcut::Strike => "~~mot~~\n",
        Shortcut::Code => "`mot`\n",
        Shortcut::Color => "<c:red>mot</c>\n",
        Shortcut::Highlight => "<m:yellow>mot</m>\n",
        Shortcut::Accordion => "mot\n<details open><summary></summary>\n</details>\n",
        Shortcut::Task => "- [ ] mot\n",
        Shortcut::Bullet => "- mot\n",
        Shortcut::Quote => "> mot\n",
        Shortcut::CodeBlock => "```\nmot\n```\n",
        Shortcut::Today
        | Shortcut::DayMenu
        | Shortcut::SizeMenu
        | Shortcut::ColorMenu
        | Shortcut::HighlightMenu
        | Shortcut::CodeMenu
        // Une bulle, une barre ou une fenêtre.
        | Shortcut::Link
        | Shortcut::Search
        | Shortcut::Export
        | Shortcut::TasksLeft => "mot\n",
        // Une autre note, vide.
        Shortcut::NewNote => "\n",
    }
}

// RG-370, RG-397 : chaque raccourci, avec la touche choisie et pas avec l'autre.
#[test]
fn each_shortcut_works_with_the_chosen_key_only() {
    for (chosen, right, wrong) in [
        (HeldKey::Alt, ALT, CTRL),
        (HeldKey::Ctrl, CTRL, ALT),
        (HeldKey::Off, Modifiers::NONE, ALT),
    ] {
        let mut bench = Bench::of("mot\n");
        bench.harness.state_mut().settings.shortcut_key = chosen;
        for shortcut in Shortcut::ALL.into_iter().filter(|s| *s != Shortcut::Today) {
            bench.write_again("mot\n");
            bench.press(CTRL, Key::A);
            let shift = if shortcut.has_shift(chosen) {
                Modifiers::SHIFT
            } else {
                Modifiers::NONE
            };
            bench.shortcut(wrong | shift, shortcut.letter());
            assert_eq!(bench.body(), "mot\n", "{chosen:?} {shortcut:?}");
            if chosen != HeldKey::Off {
                bench.shortcut(right | shift, shortcut.letter());
                assert_eq!(bench.body(), effect(shortcut), "{chosen:?} {shortcut:?}");
            }
        }
    }
}

// RG-371 : aussi une fois les lettres affichées.
#[test]
fn a_shortcut_works_after_the_letters_appear() {
    let mut bench = Bench::of("mot\n");
    for shortcut in Shortcut::ALL.into_iter().filter(|s| *s != Shortcut::Today) {
        bench.write_again("mot\n");
        bench.press(CTRL, Key::A);
        let held = if shortcut.has_shift(HeldKey::Alt) {
            ALT | Modifiers::SHIFT
        } else {
            ALT
        };
        bench.hold(ALT, 0.5);
        assert!(bench.are_letters_shown());
        bench.hold(held, 0.1);
        bench.shortcut(held, shortcut.letter());
        bench.hold(Modifiers::NONE, 0.1);
        assert_eq!(bench.body(), effect(shortcut), "{shortcut:?}");
        assert!(!bench.are_letters_shown());
    }
}

// RG-340 : au clavier, l'accordéon du jour, prêt à écrire.
#[test]
fn today_opens_from_the_keyboard() {
    let mut bench = Bench::of("mot\n");
    let day = NaiveDate::from_ymd_opt(2026, 12, 23).expect("a date");
    bench.harness.state_mut().today = Arc::new(move || day);
    bench.shortcut(ALT, 'J');
    bench.type_text("X");
    let today = "mot\n<details open date=2026-12-23><summary><s:h3>Mercredi 23 décembre 2026</s></summary>\nX\n</details>\n";
    assert_eq!(bench.body(), today);
    // RG-341 : après minuit, un autre.
    let next = day.succ_opt().expect("a date");
    bench.harness.state_mut().today = Arc::new(move || next);
    bench.click("Aujourd'hui");
    assert!(
        bench
            .body()
            .contains("</details>\n<details open date=2026-12-24>")
    );
}

/// Une note bien plus longue que l'écran, et le jour choisi.
fn long_journal() -> Bench {
    let mut bench = Bench::of(&"une ligne de texte\n".repeat(300));
    let day = NaiveDate::from_ymd_opt(2026, 12, 23).expect("a date");
    bench.harness.state_mut().today = Arc::new(move || day);
    bench
}

// RG-756, RG-757 : sans toucher à la note, le jour se crée à la fin, et la vue le suit.
#[test]
fn a_new_day_is_shown_at_the_end() {
    for by_keyboard in [false, true] {
        let mut bench = long_journal();
        assert_eq!(bench.note().editor.top_line(), 0);
        if by_keyboard {
            bench.shortcut(ALT, 'J');
        } else {
            bench.click("Aujourd'hui");
        }
        bench.harness.run_steps(3);
        assert_eq!(bench.cursor(), Place::new(301, 0));
        assert!(bench.shows("Mercredi 23 décembre 2026"));
        bench.type_text("X");
        assert!(bench.body().ends_with("\nX\n</details>\n"));
    }
}

// RG-755, RG-757 : le curseur est placé, puis la note défile plus bas : le titre revient à l'écran aussi.
#[test]
fn a_new_day_is_shown_above_the_view() {
    let mut bench = long_journal();
    let place = bench.row(10, 10.0);
    bench.click_at(place);
    let line = bench.cursor().line;
    let center = bench.editor().center();
    bench.scroll(center, -3000.0);
    bench.harness.run_steps(20);
    assert!(bench.note().editor.top_line() > 50);
    bench.click("Aujourd'hui");
    bench.harness.run_steps(3);
    assert_eq!(bench.cursor(), Place::new(line + 2, 0));
    // En entier, et pas seulement le bas de ses lettres.
    let mut title = None;
    bench.harness.each_shape(|shape| {
        if let Shape::Text(text) = shape
            && text.galley.text().starts_with("Mercredi 23")
        {
            title = Some(text.pos.y);
        }
    });
    let (title, top) = (title.expect("a painted title"), bench.editor().top());
    assert!(title >= top, "{title} {top}");
}

// RG-371, RG-372 : un tiers de seconde, et seulement la touche seule.
#[test]
fn the_letters_appear_while_the_key_is_held() {
    let mut bench = Bench::of("mot\n");
    bench.hold(ALT, 0.2);
    assert!(!bench.are_letters_shown());
    bench.hold(ALT, 0.3);
    assert!(bench.are_letters_shown());
    bench.harness.get_by_label("Alt + la lettre affichée");
    bench.hold(Modifiers::NONE, 0.1);
    assert!(!bench.are_letters_shown());
    // `Alt Gr`.
    bench.hold(ALT | CTRL, 1.0);
    assert!(!bench.are_letters_shown());
    bench.hold(Modifiers::NONE, 0.1);
    // `Alt` + un chiffre : rien, tant que `Alt` n'est pas relâchée.
    bench.hold(ALT, 0.1);
    bench.harness.event(Input::Key {
        key: Key::Num1,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: ALT,
    });
    bench.hold(ALT, 1.0);
    assert!(!bench.are_letters_shown());
    bench.hold(Modifiers::NONE, 0.1);
    // La fenêtre passe derrière une autre.
    bench.hold(ALT, 0.5);
    assert!(bench.are_letters_shown());
    bench.harness.input_mut().focused = false;
    bench.hold(ALT, 0.1);
    assert!(!bench.are_letters_shown());
    assert_eq!(bench.body(), "mot\n");
}

// RG-372 : un caractère tapé avec `Alt Gr` arrive normalement.
#[test]
fn alt_gr_still_types() {
    let mut bench = Bench::of("\n");
    for letter in ["{", "[", "|", "\\", "@", "#"] {
        bench.type_text(letter);
    }
    assert_eq!(bench.text(), "{[|\\@#");
}

// RG-387, RG-388, RG-389 : chaque menu, au clavier. Le curseur et la sélection ne bougent pas.
#[test]
fn a_menu_is_used_with_the_keyboard() {
    let blue = Formatting::Color(Some(TextColor::Blue));
    let green = Formatting::Highlight(Some(Highlight::Green));
    for (letter, shift, name, downs, expected) in [
        ('L', Modifiers::SHIFT, "Rouge", 4, blue),
        ('H', Modifiers::SHIFT, "Jaune", 2, green),
        ('M', Modifiers::NONE, "Petit", 2, Formatting::Size(Size::H6)),
    ] {
        let mut bench = Bench::of("un deux\ntrois\n");
        bench.note().editing.select_word(Place::new(0, 4));
        bench.shortcut(ALT | shift, letter);
        assert!(bench.has(name), "{name}");
        // Fermé sans rien changer, et rien de ce que je tape n'arrive à la note.
        bench.type_text("x");
        bench.press(ALT, Key::ArrowDown);
        bench.press(Modifiers::NONE, Key::Escape);
        assert!(!bench.has(name), "{name}");
        assert_eq!(
            (bench.text(), bench.selected()),
            ("un deux\ntrois".into(), "deux".into())
        );
        bench.shortcut(ALT | shift, letter);
        for _ in 0..downs {
            bench.press(Modifiers::NONE, Key::ArrowDown);
        }
        bench.press(Modifiers::NONE, Key::Enter);
        assert_eq!(bench.formatted(expected), ["deux"]);
        assert_eq!(bench.selected(), "deux");
        // Le clavier est revenu à la note.
        bench.type_text("X");
        assert_eq!(bench.text(), "un X\ntrois");
    }
    // Le bouton refait ce choix, puis l'enlève.
    let mut bench = Bench::of("un\n");
    bench.harness.state_mut().settings.last_color = TextColor::Blue;
    bench.press(CTRL, Key::A);
    bench.shortcut(ALT, 'L');
    assert_eq!(bench.formatted(blue), ["un"]);
    // Le choix actuel est déjà marqué : `Entrée` le garde.
    bench.shortcut(ALT | Modifiers::SHIFT, 'L');
    bench.press(Modifiers::NONE, Key::Enter);
    assert_eq!(bench.formatted(blue), ["un"]);
    bench.shortcut(ALT, 'L');
    assert!(bench.formatted(blue).is_empty());
}

// RG-389 : ouvert à la souris, un menu suit aussi le clavier.
#[test]
fn a_menu_opened_with_the_mouse_follows_the_keyboard() {
    let mut bench = Bench::of("un\n");
    bench.press(CTRL, Key::A);
    bench.click("Choisir la couleur");
    bench.press(Modifiers::NONE, Key::ArrowDown);
    bench.press(Modifiers::NONE, Key::Enter);
    let red = Formatting::Color(Some(TextColor::Red));
    assert_eq!(bench.formatted(red), ["un"]);
    assert!(!bench.has("Orange"));
}

// RG-380 : hier, demain, puis une date, au clavier et à la souris.
#[test]
fn another_day_is_chosen_from_the_menu() {
    let mut bench = Bench::of("mot\n");
    let day = NaiveDate::from_ymd_opt(2026, 12, 23).expect("a date");
    bench.harness.state_mut().today = Arc::new(move || day);
    let menu = ALT | Modifiers::SHIFT;
    bench.shortcut(menu, 'J');
    bench.press(Modifiers::NONE, Key::Enter);
    bench.shortcut(menu, 'J');
    bench.press(Modifiers::NONE, Key::ArrowDown);
    bench.press(Modifiers::NONE, Key::Enter);
    let dates = |bench: &mut Bench| -> Vec<String> {
        let body = bench.body();
        let dates = body.split("date=").skip(1);
        dates.map(|rest| rest[8..10].to_owned()).collect()
    };
    // RG-755 : dans l'ordre où ils sont créés.
    assert_eq!(dates(&mut bench), ["22", "24"]);

    bench.click("Un autre jour");
    bench.click("Choisir une date…");
    bench.press(Modifiers::NONE, Key::ArrowUp);
    bench.press(Modifiers::NONE, Key::ArrowLeft);
    bench.press(Modifiers::NONE, Key::Enter);
    assert_eq!(dates(&mut bench), ["22", "24", "15"]);
    assert!(!bench.has("Mois suivant"));

    bench.click("Un autre jour");
    bench.click("Choisir une date…");
    bench.click("Mois suivant");
    bench.click("Vendredi 1er janvier 2027");
    assert_eq!(dates(&mut bench), ["22", "24", "15", "01"]);

    let before = bench.body();
    bench.click("Un autre jour");
    bench.click("Choisir une date…");
    bench.press(Modifiers::NONE, Key::Escape);
    assert!(!bench.has("Mois suivant"));
    bench.type_text("X");
    assert_eq!(bench.body().len(), before.len() + 1);
}

// RG-380 : le calendrier est aussi large que ses sept jours, quel que soit le mois.
#[test]
fn the_calendar_is_as_wide_as_a_week() {
    let mut bench = Bench::of("mot\n");
    let day = NaiveDate::from_ymd_opt(2026, 12, 23).expect("a date");
    bench.harness.state_mut().today = Arc::new(move || day);
    bench.click("Un autre jour");
    bench.click("Choisir une date…");
    let rect = |bench: &Bench, label: &str| bench.harness.get_by_label(label).rect();
    let monday = rect(&bench, "Lundi 21 décembre 2026");
    let sunday = rect(&bench, "Dimanche 27 décembre 2026");
    assert_eq!(monday.width(), monday.height());
    for _ in 0..12 {
        let (left, right) = (rect(&bench, "Mois précédent"), rect(&bench, "Mois suivant"));
        assert!((left.left() - monday.left()).abs() < 1.0, "{left:?}");
        assert!((right.right() - sunday.right()).abs() < 1.0, "{right:?}");
        bench.click("Mois suivant");
    }
}

// RG-398 : à part de la touche des raccourcis.
#[test]
fn the_key_that_moves_a_line_is_chosen_apart() {
    for (chosen, modifiers, moves) in [
        (HeldKey::Alt, ALT, true),
        (HeldKey::Alt, CTRL, false),
        (HeldKey::Ctrl, CTRL, true),
        (HeldKey::Ctrl, ALT, false),
        (HeldKey::Off, ALT, false),
    ] {
        let mut bench = Bench::of("1\n2\n");
        bench.harness.state_mut().settings.move_key = chosen;
        bench.put_cursor(0, 0);
        bench.press(modifiers, Key::ArrowDown);
        let expected = if moves { "2\n1\n" } else { "1\n2\n" };
        assert_eq!(bench.body(), expected, "{chosen:?} {modifiers:?}");
    }
}

// RG-397, RG-398 : les deux réglages, retenus.
#[test]
fn the_keys_are_chosen_in_the_settings() {
    let tool = NotepadTool::new(logger(&AppFolder::new(None)), None);
    let window = WindowBuilder::new().size(852.0, 1300.0);
    let mut harness = window.build(tool, |ui, tool: &mut NotepadTool| {
        show_all_settings(ui, tool, Language::French);
    });
    assert!(harness.state().has_settings_group());
    harness
        .get_all_by_label("Ctrl")
        .next()
        .expect("a choice")
        .click();
    harness.run_steps(3);
    harness.get_by_label("Désactivé").click();
    harness.run_steps(3);
    let tool = harness.state_mut();
    let saved = tool.changed_settings().expect("changed settings");
    assert_eq!(saved["shortcut_key"].as_str(), Some("ctrl"));
    assert_eq!(saved["move_key"].as_str(), Some("off"));
}
