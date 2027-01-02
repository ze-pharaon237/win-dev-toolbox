use super::*;
use crate::tools::notepad::domain::text::{block_height::BlockHeight, visible_lines};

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

// RG-345 : agrandi, modifié, puis réduit. Une seule action dans la note.
#[test]
fn an_enlarged_block_comes_back_as_one_action() {
    let before =
        "- a\n  ```java\n  un\n  deux\n  ```\n- b\n".replace("\n  un\n  deux", "\nun\ndeux");
    let mut note = Editing::new(lines(&before));
    let mut block = 1..3;
    let mut enlarged = Editing::of_block(note.text().lines()[block.clone()].to_vec());
    enlarged.move_to(Place::new(1, 4), false);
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

// RG-671, RG-673, RG-676 : les choix d'un bloc sont gardés avec la note. Pas « Tout afficher ».
#[test]
fn the_choices_of_a_block_are_kept() {
    let code = "x\n".repeat(30);
    let mut editing = Editing::new(lines(&format!("a\n```java tab=2\n{code}```\n")));
    editing.set_block_height(20, BlockHeight::new(5));
    editing.set_reducing(3, true);
    editing.toggle_expanded(10);
    let written = body(&editing);
    let info = "```java tab=2 lines=5 reduce=yes\n";
    assert_eq!(written, format!("a\n{info}{code}```\n"));
    let read = lines(&written);
    let LineKind::Code(first) = read[1].kind() else {
        panic!("a code line");
    };
    assert_eq!(first.language.as_deref(), Some("java"));
    assert!(first.reduces && !first.is_expanded);
    assert_eq!(first.height, Some(BlockHeight::new(5)));
    // Ils survivent à un changement de langage, à `Entrée` et au bloc agrandi.
    editing.set_language(5, CodeLanguage::Php);
    editing.select(Selection::at(Place::new(1, 1)));
    editing.start_line();
    let enlarged = Editing::of_block(editing.text().lines()[1..32].to_vec());
    editing.replace_block(&(1..32), enlarged.text().lines());
    let info = info.replace("java", "php");
    assert_eq!(
        body(&editing),
        format!("a\n{info}x\n\n{}```\n", "x\n".repeat(29))
    );
}

// RG-378 : un choix inconnu, ou écrit deux fois, fait partie du langage. Rien n'est perdu.
#[test]
fn an_unknown_choice_stays_in_the_language() {
    for info in [
        "java lines=7",
        "lines=5 lines=10",
        "reduce=no",
        "reduce=yes cobol 85",
        "lines=100",
        "cobol 85 tab=8 reduce=yes",
    ] {
        let written = format!("```{info}\nx\n```\n");
        assert_eq!(body(&Editing::new(lines(&written))), written, "{info}");
    }
}

// RG-676 : chaque bloc a sa case.
#[test]
fn only_a_checked_block_is_reduced() {
    let block = format!("```\n{}```\n", "x\n".repeat(30));
    let mut editing = Editing::new(lines(&format!("{block}a\n{block}b\n")));
    let is_open =
        |editing: &Editing, line| visible_lines::is_expanded(editing.text().lines(), line);
    for start in [0, 31] {
        editing.toggle_expanded(start);
    }
    editing.set_reducing(31, true);
    editing.move_to(Place::new(40, 0), false);
    // Le curseur y est.
    assert!(!editing.reduce_left_blocks() && is_open(&editing, 31));
    editing.move_to(Place::new(30, 0), false);
    assert!(editing.reduce_left_blocks());
    assert!(is_open(&editing, 0) && !is_open(&editing, 31));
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
