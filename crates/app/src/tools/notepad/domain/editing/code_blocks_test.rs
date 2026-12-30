use super::*;

fn body(editing: &Editing) -> String {
    written(editing.text().lines())
}

// RG-409 : une ligne vide, un texte, une sélection, puis retour au texte.
#[test]
fn the_button_makes_a_block_then_a_text() {
    for (before, after) in [("\n", "```\nX\n```\n"), ("a\n", "a\n```\nX\n```\n")] {
        let mut editing = Editing::new(lines(before));
        editing.toggle_code_block(CodeLanguage::Plain);
        editing.type_text("X");
        assert_eq!(body(&editing), after);
    }
    let mut editing = Editing::new(lines("avant\n- [ ] un **mot**\n  - deux\naprès\n"));
    select(&mut editing, (1, 0), (2, 2));
    editing.toggle_code_block(CodeLanguage::Plain);
    assert_eq!(
        body(&editing),
        "avant\n```\n- [ ] un mot\n  - deux\n```\naprès\n"
    );
    editing.toggle_code_block(CodeLanguage::Plain);
    assert_eq!(editing.text().line(1).kind(), &LineKind::Text);
    assert_eq!(
        whole(editing.text()),
        "avant\n- [ ] un mot\n  - deux\naprès"
    );
}

// RG-328, RG-330, RG-391 : dans un bloc, rien n'est converti ni mis en forme.
#[test]
fn a_block_only_holds_plain_text() {
    let mut editing = Editing::new(lines("```\n\n```\n"));
    editing.type_text("# **un** - ");
    editing.paste(lines(
        "- [ ] **a**\n<details open><summary>b</summary>\n</details>\n",
    ));
    editing.select_all();
    editing.toggle(Formatting::Bold);
    assert_eq!(body(&editing), "```\n# **un** - a\nb\n```\n");
    assert!(formatted(&editing, Formatting::Bold).concat().is_empty());
}

// RG-410 : un bloc vide redevient un texte. Un bloc rempli ne se mélange pas au texte voisin.
#[test]
fn erasing_never_mixes_code_and_text() {
    let mut editing = Editing::new(lines("a\n```\n\n```\n"));
    editing.move_to(Place::new(1, 0), false);
    editing.erase(Reach::PreviousLetter);
    assert_eq!(body(&editing), "a\n\n");
    let note = "a\n```\nb\n```\nc\n";
    for (place, reach) in [
        ((0, 1), Reach::NextLetter),
        ((1, 0), Reach::PreviousLetter),
        ((1, 1), Reach::NextLetter),
        ((2, 0), Reach::PreviousLetter),
    ] {
        let mut editing = Editing::new(lines(note));
        editing.move_to(Place::new(place.0, place.1), false);
        editing.erase(reach);
        assert_eq!(body(&editing), note, "{place:?}");
    }
    // Une ligne de texte vide à côté disparaît.
    let mut editing = Editing::new(lines("\n```\nb\n```\n"));
    editing.erase(Reach::NextLetter);
    assert_eq!(body(&editing), "```\nb\n```\n");
}

// RG-344 : écrire au-delà de la vingtième ligne montre tout le bloc.
#[test]
fn a_block_opens_when_the_cursor_needs_it() {
    let mut editing = Editing::new(lines(&format!("```\n{}```\n", "x\n".repeat(20))));
    editing.move_to(Place::new(19, 1), false);
    editing.start_line();
    assert_eq!(editing.selection().cursor, Place::new(20, 0));
    editing.toggle_expanded(0);
    assert_eq!(editing.selection().cursor, Place::new(19, 1));
}

// RG-345 : agrandi, modifié, puis réduit. Une seule action dans la note.
#[test]
fn an_enlarged_block_comes_back_as_one_action() {
    let before =
        "- a\n  ```java\n  un\n  deux\n  ```\n- b\n".replace("\n  un\n  deux", "\nun\ndeux");
    let mut note = Editing::new(lines(&before));
    let mut block = 1..3;
    let mut enlarged = Editing::of_block(note.text().lines()[block.clone()].to_vec());
    enlarged.move_to(Place::new(1, 4), false);
    // RG-344 : aucune limite de 20 lignes ici.
    let long = Editing::of_block(lines(&format!("```\n{}```\n", "x\n".repeat(30))));
    assert!((0..30).all(|line| long.shown_instead(line).is_none()));
    for _ in 0..3 {
        // RG-410 : ici, une ligne vide ne sort pas du bloc.
        enlarged.start_line();
        block = note.replace_block(&block, enlarged.text().lines());
    }
    enlarged.type_text("trois");
    block = note.replace_block(&block, enlarged.text().lines());
    assert_eq!(block, 1..6);
    assert_eq!(body(&note), before.replace("deux", "deux\n\n\ntrois"));
    note.undo();
    assert_eq!(body(&note), before);
}

// RG-342, RG-425 : le langage change, pas le code. Annulé en une fois.
#[test]
fn the_language_of_a_block_is_changed() {
    let before = "a\n```\nun\n\ndeux\n```\n```cobol 85\nb\n```\n";
    let mut editing = Editing::new(lines(before));
    assert_eq!(editing.language(0), None);
    assert_eq!(editing.language(4), None);
    select(&mut editing, (2, 0), (2, 0));
    editing.choose_language(CodeLanguage::Java);
    assert_eq!(body(&editing), before.replacen("```", "```java", 1));
    assert_eq!(editing.language(3), Some(CodeLanguage::Java));
    editing.undo();
    assert_eq!(body(&editing), before);
}

// RG-388, RG-425 : un nouveau bloc a le langage choisi, vide ou fait d'une sélection.
#[test]
fn a_new_block_has_the_chosen_language() {
    let mut editing = Editing::new(lines("\n"));
    editing.toggle_code_block(CodeLanguage::Json);
    assert_eq!(body(&editing), "```json\n\n```\n");
    let mut editing = Editing::new(lines("a\nb\n"));
    editing.select_all();
    editing.choose_language(CodeLanguage::Shell);
    assert_eq!(body(&editing), "```shell\na\nb\n```\n");
}

// RG-342, RG-345 : le langage choisi dans un bloc agrandi revient dans la note.
#[test]
fn the_language_of_an_enlarged_block_comes_back() {
    let mut note = Editing::new(lines("```\na\n```\n"));
    let mut enlarged = Editing::of_block(note.text().lines().clone());
    enlarged.choose_language(CodeLanguage::Yaml);
    note.replace_block(&(0..1), enlarged.text().lines());
    assert_eq!(body(&note), "```yaml\na\n```\n");
}

// RG-433 : ouvert pour le curseur, un long bloc se referme quand il en sort. Pas s'il a été ouvert au bouton.
#[test]
fn a_long_block_closes_behind_the_cursor() {
    let body = format!("debut\n```\n{}```\nfin\n", "x\n".repeat(30));
    let mut editing = Editing::new(lines(&body));
    editing.go_to(25);
    assert!(editing.shown_instead(25).is_none() && !editing.close_left_block());
    // Une ligne de plus au-dessus : c'est toujours le même bloc.
    editing.move_to(Place::new(0, 0), false);
    editing.start_line();
    assert!(editing.close_left_block());
    assert_eq!(editing.shown_instead(26), Some(21));
    // Une sélection qui le touche encore le garde ouvert.
    editing.go_to(26);
    editing.move_to(Place::new(0, 0), true);
    assert!(!editing.close_left_block());
    editing.move_to(Place::new(0, 0), false);
    assert!(editing.close_left_block());

    editing.toggle_expanded(2);
    editing.go_to(26);
    editing.go_to(0);
    assert!(!editing.close_left_block());
    assert!(editing.shown_instead(26).is_none());
}

// RG-434
#[test]
fn the_length_of_a_cut_block_is_chosen() {
    let mut editing = Editing::new(lines(&format!("```\n{}```\nfin\n", "x\n".repeat(30))));
    editing.go_to(30);
    for (short, shown) in [
        (10, Some(9)),
        (50, None),
        (usize::MAX, None),
        (20, Some(19)),
    ] {
        editing.set_short_block(short);
        assert_eq!(editing.shown_instead(29), shown);
    }
}

/// Avec le curseur dans la première ligne, à cette place.
fn code_with(info: &str, text: &str, at: usize) -> Editing {
    let mut editing = Editing::new(lines(&format!("```{info}\n{text}\n```\n")));
    editing.select(Selection::at(Place::new(0, at)));
    editing
}

// RG-441 : `Tab` et `Retour arrière` dans le retrait, selon la taille du bloc.
#[test]
fn an_indent_is_typed_and_erased_whole() {
    for (info, text, at, deeper, erased) in [
        ("java", "a", 0, "    a", None),
        ("java", "      a", 6, "        a", Some("    a")),
        ("java", "    a", 4, "        a", Some("a")),
        ("java", "a  b", 3, "a   b", Some("a b")),
        ("java tab=2", "   a", 3, "    a", Some("  a")),
        ("java tab=2", "    a", 4, "      a", Some("  a")),
        ("tab=tab", "\t\ta", 2, "\t\t\ta", Some("\ta")),
        ("tab=tab", "        a", 8, "        \ta", Some("    a")),
    ] {
        let mut editing = code_with(info, text, at);
        editing.change_level(true);
        assert_eq!(whole(editing.text()), deeper, "{info} {text:?}");
        let Some(erased) = erased else { continue };
        let mut editing = code_with(info, text, at);
        editing.erase(Reach::PreviousLetter);
        assert_eq!(whole(editing.text()), erased, "{info} {text:?}");
    }
    // Hors du code, une espace à la fois.
    let mut editing = Editing::new(lines("    a\n"));
    editing.select(Selection::at(Place::new(0, 4)));
    editing.erase(Reach::PreviousLetter);
    assert_eq!(whole(editing.text()), "   a");
}

// RG-441 : la taille est gardée dans le fichier, sans toucher au code.
#[test]
fn the_indent_of_a_block_is_kept() {
    let mut editing = code_with("java", "  a\n  b", 0);
    editing.set_indent(1, CodeIndent::Two);
    let body = "```java tab=2\n  a\n  b\n```\n";
    assert_eq!(written(editing.text().lines()), body);
    assert_eq!(editing.language(0), Some(CodeLanguage::Java));
    editing.set_language(0, CodeLanguage::Plain);
    let body = "```tab=2\n  a\n  b\n```\n";
    assert_eq!(written(editing.text().lines()), body);
    // Un nouveau bloc reprend le dernier choix, au clavier aussi.
    let mut editing = Editing::new(lines("\n"));
    editing.set_new_indent(CodeIndent::Tabulation);
    editing.type_text("```");
    assert_eq!(written(editing.text().lines()), "```tab=tab\n\n```\n");
}

// RG-442
#[test]
fn a_json_block_is_formatted_in_place() {
    let mut editing = Editing::new(lines("avant\n```json tab=2\n{\"a\":[1]}\n```\napres\n"));
    editing.format_json(1).expect("some JSON");
    let expected = "avant\n```json tab=2\n{\n  \"a\": [\n    1\n  ]\n}\n```\napres\n";
    assert_eq!(written(editing.text().lines()), expected);
    editing.undo();
    assert_eq!(editing.code(1), "{\"a\":[1]}");
    let mut editing = Editing::new(lines("```json\n[\n1,\n]\n```\n"));
    let revision = editing.revision();
    assert_eq!(editing.format_json(0), Err(3));
    assert_eq!(editing.revision(), revision);
}
