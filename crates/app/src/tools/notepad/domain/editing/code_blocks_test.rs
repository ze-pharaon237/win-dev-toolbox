use super::*;

fn body(editing: &Editing) -> String {
    written(editing.text().lines())
}

// RG-409 : une ligne vide, un texte, une sélection, puis retour au texte.
#[test]
fn the_button_makes_a_block_then_a_text() {
    for (before, after) in [("\n", "```\nX\n```\n"), ("a\n", "a\n```\nX\n```\n")] {
        let mut editing = Editing::new(lines(before));
        editing.toggle_code_block();
        editing.type_text("X");
        assert_eq!(body(&editing), after);
    }
    let mut editing = Editing::new(lines("avant\n- [ ] un **mot**\n  - deux\naprès\n"));
    select(&mut editing, (1, 0), (2, 2));
    editing.toggle_code_block();
    assert_eq!(
        body(&editing),
        "avant\n```\n- [ ] un mot\n  - deux\n```\naprès\n"
    );
    editing.toggle_code_block();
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
