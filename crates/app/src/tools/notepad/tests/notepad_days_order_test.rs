//! « Ranger les jours » (evol-0030, RG-784 à RG-791).

use crate::test_bench::pointer;

use super::*;

const BUTTON: &str = "Ranger les jours";

fn day(day: u32) -> String {
    format!(
        "<details open date=2026-12-{day:02}><summary>jour {day}</summary>\ndans {day}\n</details>\n"
    )
}

/// 3, 1, 2, avec deux éléments entre eux.
fn mixed() -> String {
    let idea = "<details><summary>Idées</summary>\nune\n</details>\n";
    [&*day(3), "Relire\n", &day(1), idea, &day(2)].concat()
}

impl Bench {
    /// Les titres du premier niveau et les textes entre eux.
    fn first_level(&mut self) -> Vec<String> {
        let lines = self.note().editing.text().lines().iter();
        let lines = lines.filter(|line| line.level() == 0);
        lines.map(|line| line.text().to_owned()).collect()
    }
}

// RG-784
#[test]
fn the_button_needs_two_days() {
    let mut bench = Bench::of(&day(1));
    assert!(bench.is_grey(BUTTON));
    bench.write_again("  \n");
    assert!(bench.is_grey(BUTTON));
    // Un jour dans un autre élément ne compte pas.
    let nested = "<details open date=2026-12-01><summary>a</summary>\n<details date=2026-12-02><summary>b</summary>\nx\n</details>\n</details>\n";
    bench.write_again(nested);
    assert!(bench.is_grey(BUTTON));
    bench.write_again(&mixed());
    assert!(!bench.is_grey(BUTTON));
    bench.click("Afficher le code source");
    assert!(bench.is_grey(BUTTON));
}

// RG-785, RG-787, RG-788, RG-790, RG-791
#[test]
fn days_are_sorted_from_the_window() {
    let mut bench = Bench::of(&mixed());
    let before = bench.body();
    bench.click(BUTTON);
    for text in [
        "3 accordéons datés, du 1er au 3 décembre 2026.",
        "3 changeront de place.",
        "Entre les jours, 2 éléments ne bougeront pas :",
        "Ligne 3 : Relire",
        "Ligne 6 : Idées",
    ] {
        assert!(bench.has(text), "{text}");
    }
    assert!(!bench.has("La sélection"));
    // Les nombres suivent les choix.
    bench.click("Du plus récent au plus ancien");
    assert!(bench.has("2 changeront de place."));
    bench.click("Du plus ancien au plus récent");
    bench.click("Ranger");
    assert!(!bench.has("Ranger"));
    let sorted = ["jour 1", "Relire", "jour 2", "Idées", "jour 3"];
    assert_eq!(bench.first_level(), sorted);
    bench.press(CTRL, Key::Z);
    assert_eq!(bench.body(), before);
    bench.press(CTRL, Key::Y);
    assert_eq!(bench.first_level(), sorted);

    // Déjà dans l'ordre.
    bench.click(BUTTON);
    assert!(bench.has("Les jours sont déjà dans cet ordre.") && bench.is_grey("Ranger"));
    // RG-785 : le dernier ordre appliqué est retenu.
    bench.click("Du plus récent au plus ancien");
    bench.click("Ranger");
    bench.click(BUTTON);
    assert!(bench.is_grey("Ranger"));
}

// RG-786 : sans deux jours, une partie est grisée.
#[test]
fn a_part_without_two_days_is_grey() {
    let mut bench = Bench::of(&mixed());
    bench.put_cursor(0, 1);
    bench.click(BUTTON);
    assert!(bench.is_grey("Au-dessus du curseur") && !bench.is_grey("En dessous du curseur"));
    bench.click("Annuler");
    bench.press(CTRL, Key::A);
    bench.click(BUTTON);
    assert!(!bench.is_grey("La sélection"));
}

// RG-791 : le numéro est celui de la marge (fix-0020), et un clic mène à l'élément sans rien ranger.
#[test]
fn a_click_goes_to_what_stays() {
    let mut bench = Bench::of(&mixed());
    let before = bench.body();
    assert!(bench.margin_numbers().contains(&6));
    bench.click(BUTTON);
    bench.click("Ligne 6 : Idées");
    assert!(!bench.has("Ranger"));
    let line = bench.cursor().line;
    assert_eq!(bench.note().editing.text().line(line).text(), "Idées");
    assert_eq!((line, bench.body()), (5, before));
}

// `Échap` et « Annuler » ne changent rien. La fenêtre s'utilise au clavier.
#[test]
fn nothing_changes_without_an_answer() {
    let mut bench = Bench::of(&mixed());
    let before = bench.body();
    bench.click(BUTTON);
    bench.press(Modifiers::NONE, Key::Escape);
    assert!(!bench.has("Ranger") && bench.body() == before);
    bench.click(BUTTON);
    bench.click("Annuler");
    assert!(!bench.has("Ranger") && bench.body() == before);

    bench.click(BUTTON);
    for _ in 0..20 {
        bench.press(Modifiers::NONE, Key::Tab);
        if bench
            .harness
            .get_by_label("Ranger")
            .accesskit_node()
            .is_focused()
        {
            bench.press(Modifiers::NONE, Key::Enter);
            let titles = bench.first_level();
            assert_eq!(titles[0], "jour 1");
            return;
        }
    }
    panic!("never reached");
}

// RG-789, RG-791 : la plus petite fenêtre (RG-04), une longue liste, dans les deux langues.
#[test]
fn the_window_fits_in_the_smallest_app() {
    let nested = "<details><summary>x</summary>\n<details date=2026-12-09><summary>y</summary>\nz\n</details>\n</details>\n";
    let body = [&*day(3), &"Un texte\n".repeat(300), nested, &day(1)].concat();
    for (language, name, sort) in [
        (Language::French, BUTTON, "Ranger"),
        (Language::English, "Sort the days", "Sort"),
    ] {
        let mut bench = Bench::with(&AppFolder::new(None), language, Arc::new(|| {}));
        bench.click(&Texts::of(language).new_note_help.clone());
        // La fenêtre se place dans toute l'appli, et non dans la seule place de l'outil.
        bench.harness.set_size(vec2(900.0, 600.0));
        bench.write_again(&body);
        bench.press(CTRL, Key::A);
        bench.click(name);
        let window = bench.harness.ctx.content_rect();
        let button = bench
            .harness
            .query_all_by_label(sort)
            .last()
            .expect("the button");
        assert!(
            window.contains_rect(button.rect()),
            "{language:?} {:?}",
            button.rect()
        );
        let title = Texts::of(language).days_order.clone();
        assert!(window.contains_rect(bench.rect(&title)), "{language:?}");
        assert!(bench.has(&Texts::of(language).nested_days(1)));
        // RG-739
        // Derrière la fenêtre, plus rien ne répond.
        let mut missed = pointer::without_a_hand(&mut bench.harness);
        let texts = Texts::of(language);
        let own = [
            &texts.oldest_first,
            &texts.whole_note,
            &texts.selection,
            &texts.sort,
        ];
        missed.retain(|name| own.iter().any(|own| name.ends_with(&***own)));
        assert!(missed.is_empty(), "{missed:#?}");
    }
}
