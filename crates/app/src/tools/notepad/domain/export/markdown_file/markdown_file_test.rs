use super::*;
use crate::tools::notepad::domain::{
    random_test::{PIECES, Random},
    text::line::Address,
    written_test::lines,
};

fn exported(body: &str) -> String {
    write(&lines(body))
}

// RG-367 : chaque mise en forme que le Markdown connaît. RG-428 : le reste est perdu, pas le texte.
#[test]
fn each_formatting_is_written() {
    for (source, expected) in [
        (
            "**un** *deux* ~~trois~~ `quatre`",
            "**un** *deux* ~~trois~~ `quatre`",
        ),
        (
            "[le suivi](https://a.test/b_c)",
            "[le suivi](https://a.test/b_c)",
        ),
        (
            "[un **mot**](https://a.test)",
            "[un **mot**](https://a.test)",
        ),
        ("voir https://a.test/b_(c).", "voir <https://a.test/b_(c)>."),
        (
            "<u>a</u> <c:red>b</c> <m:yellow>c</m> <s:h1>d</s>",
            "<u>a</u> b c d",
        ),
        // Les marques ne touchent pas une espace à l'intérieur.
        ("a** b **c", "a **b** c"),
        ("<u>**a**</u>b", "<u>**a**</u>b"),
        ("**un *deux***", "**un *deux***"),
        ("***un** deux*", "***un** deux*"),
    ] {
        assert_eq!(exported(source), expected, "{source}");
    }
}

// RG-377, RG-428 : ce qui a un sens en Markdown reste du texte.
#[test]
fn a_text_that_looks_like_markdown_is_protected() {
    let styles = [
        ("a*b_c`d~[e]<f>", "a\\*b_c\\`d\\~\\[e\\]\\<f>"),
        ("_a_ C:\\temp", "\\_a\\_ C:\\\\temp"),
        ("&amp; A&B $x$", "\\&amp; A&B \\$x\\$"),
        ("# a", "\\# a"),
        ("#a", "#a"),
        ("- a", "\\- a"),
        ("-5", "-5"),
        ("---", "\\---"),
        ("==", "\\=="),
        ("> a", "\\> a"),
        ("12. a", "12\\. a"),
        ("12.5", "12.5"),
        ("|--|", "\\|--|"),
        ("  a", "\u{a0}\u{a0}a"),
        ("\ta", "\u{a0}\u{a0}\u{a0}\u{a0}a"),
    ];
    for (text, expected) in styles {
        let line = Arc::new(Line::plain(text));
        assert_eq!(write(&[line]), expected, "{text}");
    }
    let address: Address = "https://a.test".into();
    let image = Line::plain("oui!ici").linked(4..7, Some(&address));
    assert_eq!(write(&[Arc::new(image)]), "oui\\![ici](https://a.test)");
}

const NOTE: &str = "\
<details open><summary>Mercredi</summary>
prête
la suite
- [ ] Vérifier
  - [x] Base
    un texte
- Autre
  ```java
return 1;

  ```
<details><summary>Détails #</summary>
caché
</details>
</details>
<details><summary>Mardi</summary>
</details>

un
- a
fin
";

// RG-428 : titres, retrait des listes, blocs, et un trait à la fin d'un accordéon.
#[test]
fn the_structure_of_a_note_is_kept() {
    let expected = "\
# Mercredi

prête  \nla suite

- [ ] Vérifier
  - [x] Base  \n    un texte
- Autre

  ```java
  return 1;

  ```

## Détails \\#

caché

# Mardi

---

un

- a

fin";
    let found = exported(NOTE);
    // La ligne vide de la note s'ajoute au trait.
    assert_eq!(found.replace("\n\n\n", "\n\n"), expected);
}

// RG-428 : le Markdown n'a que six niveaux de titre.
#[test]
fn a_deep_accordion_becomes_a_bold_line() {
    let open = "<details open><summary>a</summary>\n".repeat(8);
    let found = exported(&format!("{open}{}", "</details>\n".repeat(8)));
    let titles: Vec<&str> = found.split("\n\n").collect();
    assert_eq!(
        titles,
        [
            "# a", "## a", "### a", "#### a", "##### a", "###### a", "**a**", "**a**"
        ]
    );
}

// Entre deux accordéons, une ligne vide ne fait pas de trait.
#[test]
fn a_blank_line_between_accordions_adds_no_rule() {
    let one = "<details><summary>a</summary>\n</details>\n";
    assert_eq!(exported(&format!("{one}\n{one}")), "# a\n\n# a");
    assert_eq!(exported(&format!("{one}\n")), "# a");
}

// RG-538 : une ligne entière garde son titre, dans un accordéon ou non. Un morceau de ligne le perd, comme
// ce qui n'est pas un texte.
#[test]
fn a_whole_line_keeps_its_title() {
    for (level, name) in (1..).zip(["h1", "h2", "h3", "h4", "h5", "h6"]) {
        let marks = "#".repeat(level);
        let title = format!("<s:{name}>Un *mot* \\#</s>");
        let expected = format!("{marks} Un *mot* \\#");
        assert_eq!(exported(&title), expected);
        let inside = format!("<details open><summary>a</summary>\n{title}\nb\n</details>\n");
        assert_eq!(exported(&inside), format!("# a\n\n{expected}\n\nb"));
        assert_eq!(exported(&format!("un <s:{name}>mot</s>")), "un mot");
        for mark in ["- ", "- [ ] ", "> "] {
            assert_eq!(
                exported(&format!("{mark}<s:{name}>a</s>")),
                format!("{mark}a")
            );
        }
    }
    assert_eq!(exported("<s:small>a</s>"), "a");
    assert_eq!(exported("<s:h1>a</s><s:h2>b</s>"), "ab");
}

/// Enlève les protections, les marques et les espaces.
fn plain(markdown: &str) -> String {
    let mut plain = String::new();
    let mut letters = markdown.chars();
    while let Some(letter) = letters.next() {
        let letter = if letter == '\\' {
            letters.next()
        } else {
            Some(letter)
        };
        plain.extend(letter.filter(|letter| !letter.is_whitespace()));
    }
    plain
}

// RG-377 : sans mise en forme, chaque caractère est encore là, une seule fois.
#[test]
fn no_letter_is_lost() {
    let mut random = Random::new();
    for _ in 0..4_000 {
        let text: String = (0..random.below(9)).map(|_| random.pick(&PIECES)).collect();
        let line = Line::plain(text.as_str());
        if !line.addresses(&(0..text.len())).is_empty() {
            continue;
        }
        let expected: String = text
            .chars()
            .filter(|letter| !letter.is_whitespace())
            .collect();
        assert_eq!(plain(&write(&[Arc::new(line)])), expected, "{text}");
    }
    // Avec, rien ne plante, et chaque marque ouverte est fermée.
    for _ in 0..4_000 {
        let count = 1 + random.below(8);
        write(&random.lines(count));
    }
}
