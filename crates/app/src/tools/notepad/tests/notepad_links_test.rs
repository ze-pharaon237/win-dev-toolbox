//! Les liens : les mettre, les copier et voir leur adresse (F-69).

use eframe::egui::CursorIcon;

use super::*;

const ALT: Modifiers = Modifiers::ALT;

impl Bench {
    /// Ce qui est copié par un clic à cet endroit.
    pub(super) fn copied_at(&mut self, at: Pos2) -> Option<String> {
        self.button(at, PointerButton::Primary, true, Modifiers::NONE);
        self.copied_by(Input::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        })
    }
}

// RG-349, RG-423 : un clic copie l'adresse et le dit. Une adresse sans lien n'est qu'un texte. À côté du texte, ou en le sélectionnant, rien n'est copié.
#[test]
fn a_click_copies_a_link() {
    let mut bench = Bench::of(
        "[le suivi](https://a.test/suivi)\n[https://b.test](https://b.test)\nhttps://c.test\n",
    );
    let link = bench.row(0, 20.0);
    assert_eq!(
        bench.copied_at(link).as_deref(),
        Some("https://a.test/suivi")
    );
    assert!(bench.has("Lien copié"));
    let written = bench.row(1, 20.0);
    assert_eq!(bench.copied_at(written).as_deref(), Some("https://b.test"));
    for place in [bench.row(0, 300.0), bench.row(1, 300.0), bench.row(2, 20.0)] {
        assert_eq!(bench.copied_at(place), None);
    }

    let mut bench = Bench::of("[le suivi du projet](https://a.test/suivi)\n");
    let (start, end) = (bench.row(0, 2.0), bench.row(0, 90.0));
    bench.drag(start, end);
    assert!(!bench.selected().is_empty());
    assert!(!bench.has("Lien copié"));
}

// RG-349 : l'adresse au survol. RG-392 : la main montre ce qui se clique.
#[test]
fn the_address_is_shown_under_the_mouse() {
    let mut bench = Bench::of("[le suivi](https://a.test/suivi) mot\n");
    let place = bench.row(0, 20.0);
    bench.harness.hover_at(place);
    bench.harness.run_steps(20);
    assert!(bench.has("https://a.test/suivi"));
    let cursor = |bench: &Bench| bench.harness.output().platform_output.cursor_icon;
    assert_eq!(cursor(&bench), CursorIcon::PointingHand);
    let place = bench.row(0, 300.0);
    bench.harness.hover_at(place);
    bench.harness.run_steps(20);
    assert!(!bench.has("https://a.test/suivi"));
    assert_eq!(cursor(&bench), CursorIcon::Text);
}

// RG-348, RG-422 : au clavier, du début à la fin.
#[test]
fn a_link_is_put_with_the_keyboard() {
    let mut bench = Bench::of("un mot ici\n");
    bench.note().editing.select_word(Place::new(0, 4));
    bench.shortcut(ALT, 'K');
    assert!(bench.has("Adresse") && !bench.has("Texte à afficher (vide : l'adresse)"));
    // Une adresse incomplète n'est pas acceptée.
    bench.type_text("a.test");
    bench.press(Modifiers::NONE, Key::Enter);
    assert_eq!(bench.body(), "un mot ici\n");
    for _ in 0.."a.test".len() {
        bench.press(Modifiers::NONE, Key::Backspace);
    }
    bench.type_text("https://a.test");
    bench.press(Modifiers::NONE, Key::Enter);
    assert_eq!(bench.body(), "un [mot](https://a.test) ici\n");
    assert!(!bench.has("Adresse"));
    // Le clavier est revenu à la note, après le lien.
    bench.type_text("s");
    assert_eq!(bench.body(), "un [mot](https://a.test)s ici\n");
}

// RG-422 : `Échap`, le raccourci et un clic ailleurs ferment la bulle sans rien changer.
#[test]
fn the_bubble_closes_without_changing_the_note() {
    let body = "un [mot](https://a.test) ici\n";
    for closes in [
        |bench: &mut Bench| bench.press(Modifiers::NONE, Key::Escape),
        |bench: &mut Bench| bench.shortcut(ALT, 'K'),
        |bench: &mut Bench| bench.click("Lien"),
        |bench: &mut Bench| {
            let place = bench.row(5, 10.0);
            bench.click_at(place);
        },
    ] {
        let mut bench = Bench::of(body);
        bench.put_cursor(0, 4);
        bench.click("Lien");
        assert!(bench.has("Retirer le lien"));
        bench.type_text("x");
        closes(&mut bench);
        assert!(!bench.has("Retirer le lien"));
        assert_eq!(bench.body().trim_end(), body.trim_end());
        assert!(bench.selected().is_empty());
    }
}

// RG-422 : le lien sous le curseur est enlevé. Sans sélection, le texte est demandé.
#[test]
fn a_link_is_removed_or_added_without_a_selection() {
    let mut bench = Bench::of("un [mot](https://a.test) ici\n");
    bench.put_cursor(0, 4);
    bench.click("Lien");
    bench.click("Retirer le lien");
    assert_eq!(bench.body(), "un mot ici\n");

    let mut bench = Bench::of("un \n");
    bench.put_cursor(0, 3);
    bench.click("Lien");
    bench.type_text("https://a.test");
    bench.press(Modifiers::NONE, Key::Tab);
    bench.type_text("mot");
    bench.click("Valider");
    assert_eq!(bench.body(), "un [mot](https://a.test)\n");
}

// RG-422 : pas de lien dans un bloc de code.
#[test]
fn the_button_does_nothing_in_a_block() {
    let mut bench = Bench::of("```\nmot\n```\n");
    bench.put_cursor(0, 1);
    bench.shortcut(ALT, 'K');
    assert!(!bench.has("Adresse"));
}

// RG-423 : à l'espace et à `Entrée`. `Ctrl` + `Z` ne retire que le lien, et il ne revient pas tout seul.
#[test]
fn a_typed_address_becomes_a_link() {
    let mut bench = Bench::new("");
    bench.type_text("voir https://a.test");
    assert_eq!(bench.body(), "voir https://a.test\n");
    bench.type_text(" ");
    let linked = "voir [https://a.test](https://a.test)";
    assert_eq!(bench.body(), format!("{linked} \n"));
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.body(), "voir https://a.test \n");
    bench.type_text("b ");
    bench.press(Modifiers::NONE, Key::Enter);
    assert_eq!(bench.body(), "voir https://a.test b \n\n");

    let mut bench = Bench::new("");
    bench.type_text("voir https://a.test");
    bench.press(Modifiers::NONE, Key::Enter);
    assert_eq!(bench.body(), format!("{linked}\n\n"));
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), "voir https://a.test\n");
    // RG-395 : réglage désactivé.
    bench.harness.state_mut().settings.converts_markdown = false;
    bench.type_text("https://b.test ");
    assert!(!bench.body().contains("]("));
}

// RG-423 : au collage. `Ctrl` + `Z` rend le texte seul, puis enlève le collage.
#[test]
fn a_pasted_address_becomes_a_link() {
    let mut bench = Bench::of("https://z.test \n");
    bench.press(CTRL, Key::End);
    bench.paste("un https://a.test, deux\r\nhttps://b.test");
    let typed = "https://z.test ";
    let linked = "un [https://a.test](https://a.test), deux\n[https://b.test](https://b.test)\n";
    assert_eq!(bench.body(), format!("{typed}{linked}"));
    bench.press(CTRL, Key::Z);
    assert_eq!(
        bench.text(),
        format!("{typed}un https://a.test, deux\nhttps://b.test")
    );
    assert!(!bench.body().contains("]("));
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.text(), typed);

    // RG-393 : en texte brut. RG-328 : dans du code.
    bench.harness.event(Input::Key {
        key: Key::V,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: CTRL | Modifiers::SHIFT,
    });
    bench.harness.step();
    bench.paste("https://a.test");
    assert!(!bench.body().contains("]("));
    let mut bench = Bench::of("```\n\n```\n");
    bench.paste("https://a.test");
    assert_eq!(bench.body(), "```\nhttps://a.test\n```\n");
}

// RG-432 : le clic droit copie l'adresse ou le texte. Ailleurs, le menu ne change pas.
#[test]
fn the_right_click_copies_a_link() {
    for (item, expected) in [
        ("Copier l'adresse", "https://a.test"),
        ("Copier le texte", "le suivi"),
    ] {
        let mut bench =
            Bench::of("[le suivi](https://a.test) mot\n[https://b.test](https://b.test)\n");
        let elsewhere = bench.row(0, 300.0);
        bench.click_with(elsewhere, PointerButton::Secondary, Modifiers::NONE);
        assert!(bench.has("Coller en texte brut") && !bench.has(item));
        bench.press(Modifiers::NONE, Key::Escape);
        let link = bench.row(0, 20.0);
        bench.click_with(link, PointerButton::Secondary, Modifiers::NONE);
        let place = bench.rect(item).center();
        assert_eq!(bench.copied_at(place).as_deref(), Some(expected));
        // Le texte de celui-ci est son adresse : une seule ligne suffit.
        let link = bench.row(1, 20.0);
        bench.click_with(link, PointerButton::Secondary, Modifiers::NONE);
        assert!(bench.has("Copier l'adresse") && !bench.has("Copier le texte"));
    }
}
