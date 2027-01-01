use super::*;
use crate::tools::notepad::domain::{
    editing::{Editing, Selection},
    random_test::{PIECES, Random},
    text::{
        note_text::Place,
        style::{Formatting, Size},
    },
};

const SOURCE: &str = "\
Titre
=====

### Un __titre__ ###

* un  avec `code`
    + deux
    + [x] trois
*   quatre
  - cinq

1. un
2. _deux_

| a | *b* |
|---|---|

~~~ js title=\"x\"
let a_b_ = 1;
~~~
> > cité  
suite\\*\\*
- ```
  code
  ```

![image](a_b_.png) <b>x</b>
***
fin
";

fn editing(text: &str) -> (Original, Editing) {
    let original = Original::read(text.as_bytes()).expect("some text");
    let mut editing = Editing::new(original.lines(FileFormat::Markdown));
    editing.keep_to_markdown();
    (original, editing)
}

fn written(original: &Original, editing: &Editing) -> String {
    let bytes = original.write(editing.text().lines(), FileFormat::Markdown);
    String::from_utf8(bytes).expect("some text")
}

/// Le curseur au bout de la ligne qui contient ce texte.
fn go_to_end_of(editing: &mut Editing, text: &str) {
    let mut lines = editing.text().lines().iter();
    let line = lines.position(|line| line.text().contains(text));
    let line = line.unwrap_or_else(|| panic!("{text}"));
    let at = editing.text().line(line).text().len();
    editing.select(Selection::at(Place::new(line, at)));
}

// RG-445 : rien n'a changé, le fichier non plus. Avec les fins de ligne de Windows, ou mélangées.
#[test]
fn an_untouched_file_is_written_as_it_was() {
    let mixed = SOURCE.replacen('\n', "\r\n", 5);
    let windows = format!("\u{feff}{}", SOURCE.replace('\n', "\r\n"));
    for source in [
        SOURCE,
        SOURCE.trim_end(),
        &windows,
        &mixed,
        "",
        "\n",
        "\n\n a",
    ] {
        let original = Original::read(source.as_bytes()).expect("some text");
        for format in [FileFormat::Markdown, FileFormat::Text] {
            let lines = original.lines(format);
            assert_eq!(original.write(&lines, format), source.as_bytes());
        }
    }
}

// RG-445 : seule la ligne modifiée change, et elle garde sa marque.
#[test]
fn only_the_changed_line_is_rewritten() {
    for (line, expected) in [
        ("Un titre", "### Un **titreX** ###\n"),
        ("un  avec", "* un  avec `codeX`\n"),
        ("deux", "    + deuxX\n"),
        ("trois", "    + [x] troisX\n"),
        ("quatre", "*   quatreX\n"),
        ("cité", "> > citéX  \n"),
        ("suite", "suite\\*\\*X\n"),
        ("2. deux", "2. *deuxX*\n"),
        ("| *b*", "| a | *b* |X\n"),
        ("![image]", "![image](a_b_.png) <b>x</b>X\n"),
        ("let a_b_", "let a_b_ = 1;X\n"),
        ("fin", "finX\n"),
    ] {
        let (original, mut editing) = editing(SOURCE);
        go_to_end_of(&mut editing, line);
        editing.type_text("X");
        let written = written(&original, &editing);
        let changed: Vec<(&str, &str)> = SOURCE
            .lines()
            .zip(written.lines())
            .filter(|(old, new)| old != new)
            .collect();
        assert_eq!(changed.len(), 1, "{line} {changed:?}");
        assert_eq!(changed[0].1, expected.trim_end_matches('\n'), "{line}");
        assert_eq!(written.lines().count(), SOURCE.lines().count());
    }
}

// RG-520 : les six titres, à leur taille, et leur niveau gardé quand leur texte change.
#[test]
fn a_changed_title_keeps_its_level() {
    let source = "# a1\n##  a2\n### a3 ###\n#### **a4**\n##### a5\n###### a6\n";
    let (original, editing) = editing(source);
    let sizes = editing.text().lines()[..6].iter();
    let sizes: Vec<_> = sizes.map(|line| line.style_before(0).size).collect();
    assert_eq!(sizes, Size::TITLES);
    assert_eq!(written(&original, &editing), source);
    for number in 1..=6 {
        let (original, mut editing) = self::editing(source);
        let text = format!("a{number}");
        go_to_end_of(&mut editing, &text);
        editing.type_text("X");
        let expected = source.replace(&text, &format!("{text}X"));
        assert_eq!(written(&original, &editing), expected);
    }
    // Un titre tapé dans le fichier, puis un autre niveau à la place du premier.
    let (original, mut editing) = self::editing("# un\n");
    editing.select(Selection::at(Place::new(0, 0)));
    editing.type_text("#### ");
    go_to_end_of(&mut editing, "un");
    editing.start_line();
    editing.type_text("##### deux");
    assert_eq!(written(&original, &editing), "#### un\n##### deux\n");
}

// Cocher, ou changer de place, ne réécrit pas le texte d'une ligne.
#[test]
fn a_moved_or_checked_line_keeps_its_text() {
    let source = "* [ ] __un__\n* [X] _deux_\n* trois\n";
    let (original, mut editing) = editing(source);
    editing.toggle_done(0);
    assert_eq!(
        written(&original, &editing),
        "* [x] __un__\n* [X] _deux_\n* trois\n"
    );
    let source = "- a\n  - __b__\n*   c\n    1. _d_\n";
    let (original, mut editing) = self::editing(source);
    // Tout en haut : la dernière puce, avec ce qu'elle contient.
    editing.select(Selection::at(Place::new(2, 0)));
    editing.move_element(2, crate::tools::notepad::domain::editing::Direction::Up);
    assert_eq!(
        written(&original, &editing),
        "*   c\n    1. _d_\n- a\n  - __b__\n"
    );
}

// RG-446 : ce que le fichier ne peut pas garder n'y entre pas, même collé.
#[test]
fn only_markdown_enters_a_markdown_file() {
    let (original, mut editing) = editing("un\n");
    let copied = crate::tools::notepad::domain::written_test::lines(
        "<details open><summary><c:red>a</c></summary>\n- **b** <m:yellow>c</m>\n</details>\nd <s:h1>e</s>\n",
    );
    editing.select(Selection::at(Place::new(1, 0)));
    editing.paste(copied);
    editing.start_line();
    editing.type_text(">> cité");
    let expected = "un\na\n- **b** c\nd e\n> cité";
    assert_eq!(written(&original, &editing), expected);
    let (original, mut editing) = self::editing("");
    editing.type_text("# un");
    editing.start_line();
    editing.type_text("+ *deux* 2 * 3");
    assert_eq!(written(&original, &editing), "# un\n+ *deux* 2 * 3");
}

// RG-448
#[test]
fn only_utf8_text_is_read() {
    assert_eq!(Original::read(&[0xff, 0xfe, b'a', 0]), None);
    assert_eq!(Original::read(b"a\0b"), None);
    assert_eq!(Original::read(&[b'a', 0xe9]), None);
}

// RG-446 : un `.txt` reste tel quel, retraits et marques compris.
#[test]
fn a_text_file_has_no_formatting() {
    let source = "# un\r\n\t- *deux*\n  trois";
    let original = Original::read(source.as_bytes()).expect("some text");
    let mut editing = Editing::of_block(original.lines(FileFormat::Text));
    editing.select(Selection::at(Place::new(1, 0)));
    editing.start_line();
    editing.type_text("> a ");
    let bytes = original.write(editing.text().lines(), FileFormat::Text);
    let expected = "# un\r\n\r\n> a \t- *deux*\r\n  trois";
    assert_eq!(String::from_utf8(bytes).expect("some text"), expected);
}

// RG-445 : au hasard, chaque ligne du fichier que je n'ai pas touchée est toujours là.
#[test]
fn random_changes_keep_the_other_lines() {
    let mut random = Random::new();
    for _ in 0..400 {
        let mut source = String::new();
        for _ in 0..12 {
            let prefix = random.pick(&[
                "", "", "- ", "* ", "  - ", "    + ", "> ", "# ", "### ", "##### ", "1. ",
            ]);
            source.push_str(prefix);
            source.push_str("ligne ");
            for _ in 0..random.below(4) {
                source.push_str(PIECES[random.below(PIECES.len())]);
            }
            source.push('\n');
        }
        let (original, mut editing) = editing(&source);
        assert_eq!(written(&original, &editing), source);
        let line = random.below(editing.text().lines().len());
        if editing.text().line(line).kind().is_code() {
            continue;
        }
        editing.select(Selection::at(Place::new(line, 0)));
        editing.toggle(Formatting::Bold);
        editing.type_text("X");
        let written = written(&original, &editing);
        let old: Vec<&str> = source.split('\n').collect();
        let new: Vec<&str> = written.split('\n').collect();
        let changed = old.iter().zip(&new).filter(|(old, new)| old != new);
        assert_eq!(old.len(), new.len(), "{source:?}");
        assert!(changed.count() <= 1, "{source:?} {written:?}");
    }
}
