use super::{history::LIMIT, *};
use crate::{
    core::code_colors::CodeLanguage,
    tools::notepad::domain::{
        copied_text::{CopiedText, whole},
        markdown::{LINE_KINDS, LINE_STARTS, MARKS},
        random_test::{PIECES, Random},
        text::style::{Formatting, Highlight, Size, TextColor},
        written_test::{assert_levels, lines, written},
    },
};

#[path = "accordions_test.rs"]
mod accordions_test;
#[path = "code_blocks_test.rs"]
mod code_blocks_test;
#[path = "new_styles_test.rs"]
mod new_styles_test;
#[path = "structure_test.rs"]
mod structure_test;

fn editing(text: &str) -> Editing {
    let lines = CopiedText::default().paste(text, false);
    Editing::new(lines)
}

fn select(editing: &mut Editing, anchor: (usize, usize), cursor: (usize, usize)) {
    editing.select(Selection {
        anchor: Place::new(anchor.0, anchor.1),
        cursor: Place::new(cursor.0, cursor.1),
    });
}

/// Une note avec un peu de tout.
const OPEN_NOTE: &str = "\
<details open><summary>Jour</summary>
- [ ] un
  - [x] deux
<details open><summary>Dedans</summary>
- trois
</details>
```
a = 1
b = 2
```
</details>
fin
";

/// Le texte mis en forme de toute la note, ligne par ligne.
fn formatted(editing: &Editing, formatting: Formatting) -> Vec<String> {
    let lines = editing.text().lines().iter();
    lines
        .map(|line| {
            let runs = line.runs().filter(|(_, style)| formatting.is_in(*style));
            runs.map(|(range, _)| &line.text()[range]).collect()
        })
        .collect()
}

/// Les compteurs tenus à jour, comparés à un vrai comptage.
fn assert_counts(editing: &Editing) {
    let text = whole(editing.text());
    let characters = text.chars().filter(|letter| *letter != '\n').count();
    assert_eq!(editing.text().characters(), characters);
    let breaks = editing.text().lines().len() - 1;
    assert_eq!(editing.text().bytes(), text.len() - breaks);
}

#[test]
fn typing_replaces_the_selection_across_lines() {
    let mut editing = editing("un\ndeux\ntrois");
    select(&mut editing, (2, 2), (0, 1));
    editing.type_text("X");
    assert_eq!(whole(editing.text()), "uXois");
    assert_eq!(editing.selection(), Selection::at(Place::new(0, 2)));
    editing.start_line();
    editing.type_text("é");
    assert_eq!(whole(editing.text()), "uX\néois");
    editing.erase(Reach::PreviousLetter);
    editing.erase(Reach::PreviousLetter);
    editing.erase(Reach::NextLetter);
    assert_eq!(whole(editing.text()), "uXis");
    assert_counts(&editing);
}

// RG-324
#[test]
fn words_lines_and_everything_can_be_selected() {
    let mut editing = editing("un deux\ntrois");
    editing.select_word(Place::new(0, 5));
    assert_eq!(editing.selected_lines()[0].text(), "deux");
    editing.select_line(0);
    assert_eq!(editing.selected_lines()[0].text(), "un deux");
    editing.select_all();
    assert_eq!(editing.selected_lines().len(), 2);
    // Une flèche referme la sélection de son côté.
    editing.step(Reach::PreviousLetter, false);
    assert_eq!(editing.selection(), Selection::default());
    editing.step(Reach::NextWord, true);
    assert_eq!(editing.selected_lines()[0].text(), "un ");
}

// RG-325 : une frappe suivie est une seule action, qu'un déplacement du curseur termine.
#[test]
fn letters_typed_in_a_row_are_undone_together() {
    let mut editing = editing("");
    editing.type_text("un");
    editing.type_text(" deux");
    editing.step(Reach::PreviousLetter, false);
    editing.step(Reach::NextLetter, false);
    editing.type_text("!");
    editing.undo();
    assert_eq!(whole(editing.text()), "un deux");
    editing.undo();
    assert_eq!(whole(editing.text()), "");
    editing.undo();
    editing.redo();
    editing.redo();
    editing.redo();
    assert_eq!(whole(editing.text()), "un deux!");
    // Une nouvelle frappe oublie ce qui était à rétablir.
    editing.undo();
    editing.type_text("?");
    editing.redo();
    assert_eq!(whole(editing.text()), "un deux?");
}

// RG-325 : mille modifications au hasard, toutes annulées, puis toutes rétablies.
#[test]
fn a_thousand_random_changes_can_be_undone_and_redone() {
    let mut random = Random::new();
    // RG-412 : tout est ouvert, car replier ne s'annule pas.
    let mut editing = Editing::new(lines(OPEN_NOTE));
    let before = editing.text().lines().clone();
    let mut done = 0;
    while done < 1000 {
        let place = |random: &mut Random, editing: &Editing| {
            let line = random.below(editing.text().lines().len());
            let at = random.place(editing.text().line(line).text());
            Place::new(line, at)
        };
        let anchor = place(&mut random, &editing);
        let cursor = if random.below(2) == 0 {
            anchor
        } else {
            place(&mut random, &editing)
        };
        editing.select(Selection { anchor, cursor });
        let revision = editing.revision();
        let line = cursor.line;
        match random.below(16) {
            0 | 1 => editing.type_text(random.pick(&PIECES)),
            2 => editing.start_line(),
            3 => editing.erase(Reach::PreviousWord),
            4 => editing.toggle(random.formatting()),
            5 => {
                let pasted = [random.text(), random.text(), random.text()].join("\n");
                editing.paste(CopiedText::default().paste(&pasted, false));
            }
            6 => editing.change_level(random.below(2) == 0),
            7 => editing.toggle_kind(&LINE_KINDS[random.below(3)].1),
            8 => editing.add_accordion(),
            9 => {
                let direction = random.pick(&[Direction::Up, Direction::Down]);
                editing.move_element(line, direction);
            }
            10 => editing.toggle_done(line),
            11 => editing.toggle_code_block(CodeLanguage::Plain),
            12 if random.below(4) == 0 => editing.remove_element(line),
            13 => {
                let copied = editing.selected_lines();
                editing.paste(copied);
            }
            14 => editing.write_below(),
            _ => editing.erase(Reach::NextLetter),
        }
        done += usize::from(editing.revision() != revision);
        assert_counts(&editing);
        assert_levels(editing.text().lines());
    }
    let after = editing.text().lines().clone();
    assert_ne!(after, before);
    let mut revision = 0;
    while revision != editing.revision() {
        revision = editing.revision();
        editing.undo();
    }
    assert_eq!(editing.text().lines(), &before);
    revision = 0;
    while revision != editing.revision() {
        revision = editing.revision();
        editing.redo();
    }
    assert_eq!(editing.text().lines(), &after);
    assert_counts(&editing);
}

// RG-326 : les plus anciennes sont oubliées. RG-402 : jamais la dernière.
#[test]
fn the_history_is_bounded_but_keeps_the_last_action() {
    let megabyte = "x".repeat(1024 * 1024);
    let mut editing = editing(&megabyte);
    for _ in 0..15 {
        editing.select_all();
        editing.paste(CopiedText::default().paste(&megabyte, true));
        assert!(editing.history.memory() <= LIMIT);
    }

    let large = "y".repeat(LIMIT + 1);
    editing.select_all();
    editing.paste(CopiedText::default().paste(&large, true));
    editing.select_all();
    editing.erase(Reach::PreviousLetter);
    assert!(editing.text().is_empty());
    editing.undo();
    assert_eq!(editing.text().bytes(), large.len());
    editing.redo();
    assert!(editing.text().is_empty());
    // L'action suivante libère la mémoire.
    editing.type_text("a");
    assert!(editing.history.memory() <= LIMIT);
}

// RG-329 : sur un mot, au milieu d'un mot et sur plusieurs lignes, puis enlevé.
#[test]
fn each_formatting_applies_to_the_selection_only() {
    for formatting in [
        Formatting::Bold,
        Formatting::Italic,
        Formatting::Underline,
        Formatting::Strike,
        Formatting::Code,
        Formatting::Color(Some(TextColor::Blue)),
        Formatting::Highlight(Some(Highlight::Green)),
        Formatting::Size(Size::Small),
    ] {
        let mut editing = editing("un deux\ntrois\nquatre");
        select(&mut editing, (0, 4), (0, 6));
        editing.toggle(formatting);
        assert_eq!(formatted(&editing, formatting), ["eu", "", ""]);
        // Une partie l'a déjà : tout le reste la reçoit.
        select(&mut editing, (2, 3), (0, 3));
        editing.toggle(formatting);
        assert_eq!(formatted(&editing, formatting), ["deux", "trois", "qua"]);
        assert!(formatting.is_in(editing.style_here()));
        editing.toggle(formatting);
        assert_eq!(formatted(&editing, formatting), ["", "", ""]);
        editing.undo();
        editing.undo();
        assert_eq!(formatted(&editing, formatting), ["eu", "", ""]);
    }
}

// RG-329, RG-330 : la même chose dans chaque type de ligne, mais rien dans un bloc de code.
#[test]
fn each_formatting_works_in_every_kind_of_line() {
    let bodies = [
        ("un deux\n", ["e", "deux", "mot"]),
        ("- un deux\n", ["e", "deux", "mot"]),
        ("- [ ] un deux\n", ["e", "deux", "mot"]),
        (
            "<details open><summary>un deux</summary>\n</details>\n",
            ["e", "deux", "mot"],
        ),
        ("```\nun deux\n```\n", [""; 3]),
    ];
    for (body, expected) in bodies {
        for formatting in [
            Formatting::Bold,
            Formatting::Italic,
            Formatting::Underline,
            Formatting::Strike,
            Formatting::Code,
            Formatting::Color(Some(TextColor::Blue)),
            Formatting::Highlight(Some(Highlight::Green)),
            Formatting::Size(Size::Small),
        ] {
            let after = |change: &dyn Fn(&mut Editing)| {
                let mut editing = Editing::new(lines(body));
                change(&mut editing);
                formatted(&editing, formatting).concat()
            };
            let found = [
                after(&|editing| {
                    select(editing, (0, 4), (0, 5));
                    editing.toggle(formatting);
                }),
                after(&|editing| {
                    editing.select_word(Place::new(0, 4));
                    editing.toggle(formatting);
                }),
                after(&|editing| {
                    editing.move_to(Place::new(0, 7), false);
                    editing.toggle(formatting);
                    editing.type_text("mot");
                }),
            ];
            assert_eq!(found, expected, "{body} {formatting:?}");
        }
    }
}

// RG-329 : sans sélection, pour ce que je tape ensuite. RG-332 : les boutons le montrent.
#[test]
fn a_style_chosen_without_a_selection_waits_for_typing() {
    let mut editing = editing("un ");
    editing.move_to(Place::new(0, 3), false);
    editing.toggle(Formatting::Bold);
    assert!(editing.style_here().bold);
    editing.type_text("mot");
    editing.toggle(Formatting::Bold);
    assert!(!editing.style_here().bold);
    editing.type_text(" fin");
    assert_eq!(formatted(&editing, Formatting::Bold), ["mot"]);
    // La frappe continue la mise en forme du caractère d'avant.
    editing.move_to(Place::new(0, 5), false);
    assert!(editing.style_here().bold);
    // Un clic ailleurs oublie un choix qui n'a pas servi.
    editing.toggle(Formatting::Italic);
    editing.move_to(Place::new(0, 1), false);
    assert!(!editing.style_here().italic);
}

// RG-403
#[test]
fn enter_starts_a_line_without_formatting() {
    let mut editing = editing("");
    editing.type_text("# Titre");
    editing.toggle(Formatting::Bold);
    editing.type_text(" gras");
    editing.start_line();
    assert_eq!(editing.style_here(), Style::default());
    editing.type_text("suite");
    let title = Formatting::Size(Size::H1);
    assert_eq!(formatted(&editing, title), ["Titre gras", ""]);
}

// RG-390 : `Ctrl` + `Z` juste après rend les caractères tapés.
#[test]
fn a_markdown_conversion_is_undone_first() {
    for (typed, converted) in [
        ("un **mot**", "un mot"),
        ("un ***mot***", "un mot"),
        ("# ", ""),
        ("\\# ", "# "),
    ] {
        let mut editing = editing("");
        editing.type_text(typed);
        assert_eq!(whole(editing.text()), converted);
        editing.undo();
        assert_eq!(whole(editing.text()), typed);
        assert_eq!(editing.selection().cursor.at, typed.len());
        editing.undo();
        assert_eq!(whole(editing.text()), "");
    }

    // Chaque marque, un lien compris.
    let marked = MARKS.map(|(mark, _)| format!("{mark}mot{mark}"));
    let starts = LINE_STARTS.map(|(mark, _)| mark.to_owned());
    let underline = "<u>mot</u>".to_owned();
    let link = "[mot](https://a.test)".to_owned();
    for typed in marked.into_iter().chain(starts).chain([underline, link]) {
        let mut editing = editing("");
        editing.type_text(&typed);
        assert_ne!(whole(editing.text()), typed);
        editing.undo();
        assert_eq!(whole(editing.text()), typed);
    }
}

// RG-327 : ce qui est copié ici revient avec sa mise en forme. RG-393 : sauf en texte brut.
#[test]
fn a_copy_comes_back_with_its_formatting() {
    let mut editing = editing("un deux\ntrois");
    select(&mut editing, (0, 3), (1, 5));
    editing.toggle(Formatting::Bold);
    let mut copied = CopiedText::default();
    let text = copied.keep(editing.selected_lines());
    assert_eq!(text, "deux\ntrois");
    editing.move_to(editing.text().end(), false);
    // Le presse-papiers de Windows change les fins de ligne.
    editing.paste(copied.paste("deux\r\ntrois", false));
    assert_eq!(whole(editing.text()), "un deux\ntroisdeux\ntrois");
    let bold = formatted(&editing, Formatting::Bold);
    assert_eq!(bold, ["deux", "troisdeux", "trois"]);

    editing.paste(copied.paste(&text, true));
    let bold = formatted(&editing, Formatting::Bold);
    assert_eq!(bold, ["deux", "troisdeux", "trois", ""]);
}

// RG-328, RG-391, RG-404 : un texte venu d'ailleurs reste du texte simple.
#[test]
fn a_foreign_text_stays_plain() {
    let mut editing = editing("");
    editing.toggle(Formatting::Bold);
    editing.type_text("ab");
    editing.step(Reach::PreviousLetter, false);
    let foreign = "- [ ] **un** <c:red>\n# deux";
    editing.paste(CopiedText::default().paste(foreign, false));
    assert_eq!(whole(editing.text()), format!("a{foreign}b"));
    assert_eq!(formatted(&editing, Formatting::Bold), ["a", "b"]);
}

// RG-355 : une position gardée d'un texte plus long reste dans la note.
#[test]
fn an_old_position_is_brought_back_into_the_text() {
    let editing = editing("é\nb");
    let nearest = |line, at| editing.text().nearest(Place::new(line, at));
    assert_eq!(nearest(0, 1), Place::new(0, 0));
    assert_eq!(nearest(0, 9), Place::new(0, 2));
    assert_eq!(nearest(7, 0), Place::new(1, 1));
}

// RG-440 : du Markdown collé est mis en forme, et `Ctrl` + `Z` rend le texte tel quel.
#[test]
fn pasted_markdown_is_formatted() {
    for (before, at, pasted, expected) in [
        (
            "",
            0,
            "# un\n- **deux**\nfin",
            "<s:h1>un</s>\n- **deux**\nfin\n",
        ),
        ("", 0, "- un", "- un\n"),
        ("- ", 0, "- un\n- deux", "- un\n- deux\n"),
        // Au milieu d'une ligne : les marques d'un début de ligne attendent la suivante.
        ("avant après", 6, "- *un*", "avant \\- *un*après\n"),
        (
            "avant après",
            6,
            "- un\n- deux",
            "avant \n- un\n- deuxaprès\n",
        ),
        (
            "avant après",
            6,
            "```\na_b_\n```",
            "avant \n```\na_b_\n```\naprès\n",
        ),
    ] {
        let mut editing = Editing::new(lines(before));
        editing.select(Selection::at(Place::new(0, at)));
        let old = editing.text().lines().clone();
        let plain: Lines = pasted
            .split('\n')
            .map(|text| Arc::new(Line::plain(text)))
            .collect();
        editing.paste_markdown(plain);
        let expected = lines(&expected.replace("avant \\-", "avant -"));
        assert_eq!(*editing.text().lines(), expected, "{pasted}");
        editing.undo();
        assert!(whole(editing.text()).contains(pasted), "{pasted}");
        editing.undo();
        assert_eq!(*editing.text().lines(), old, "{pasted}");
    }
}
