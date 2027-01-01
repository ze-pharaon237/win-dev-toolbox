use super::*;
use crate::tools::notepad::domain::{
    export::{self, ExportFormat},
    random_test::{PIECES, Random},
    text::{note_text::Lines, outline},
    written_test::written,
};

fn lines(text: &str) -> Lines {
    let elements = read(text).into_iter();
    elements
        .flat_map(|element| element.lines)
        .map(Arc::new)
        .collect()
}

fn result(text: &str) -> String {
    written(&lines(text))
}

// RG-440, RG-438, RG-518, RG-519 : chaque élément, écrit comme dans un fichier de note.
#[test]
fn each_element_is_read() {
    for (source, expected) in [
        ("# Un", "<s:h1>Un</s>\n"),
        ("## Un *mot* ##", "<s:h2>Un *mot*</s>\n"),
        ("### Un", "<s:h3>Un</s>\n"),
        ("#### Un", "<s:h4>Un</s>\n"),
        ("##### **Un**", "<s:h5>**Un**</s>\n"),
        ("###### Un", "<s:h6>Un</s>\n"),
        ("#3 et ####### sept", "\\#3 et ####### sept\n"),
        ("* un\n+ deux\n- trois", "- un\n- deux\n- trois\n"),
        ("- [ ] un\n- [X] deux", "- [ ] un\n- [x] deux\n"),
        ("- un\n    - deux\n- trois", "- un\n  - deux\n- trois\n"),
        ("- un\n\n  suite\n\nfin", "- un\n  \n  suite\n\nfin\n"),
        ("> un\n>deux\n> > trois\n>", "> un\n> deux\n> trois\n> \n"),
        ("~~~ java\n  a_b_\n~~~", "```java\n  a_b_\n```\n"),
        (
            "- ```\n  code\n  ```\n- fin",
            "- \n  ```\ncode\n```\n- fin\n",
        ),
        ("```\nsans fin", "```\nsans fin\n```\n"),
        ("- - -\n***\n-", "\\- - -\n\\*\\*\\*\n\\-\n"),
    ] {
        let expected = expected.replace("\\#3", "#3");
        assert_eq!(
            lines(source),
            crate::tools::notepad::domain::written_test::lines(&expected),
            "{source}"
        );
    }
}

// RG-439, RG-440 : la mise en forme d'une ligne.
#[test]
fn each_mark_is_read() {
    for (source, expected) in [
        ("**un** __deux__", "**un** **deux**"),
        ("*un* _deux_ ~~trois~~", "*un* *deux* ~~trois~~"),
        ("***un*** ___deux___", "***un*** ***deux***"),
        ("**un *deux***", "**un *deux***"),
        ("***un** deux*", "***un** deux*"),
        ("*un **deux***", "*un **deux***"),
        ("<u>un **deux**</u>", "<u>un **deux**</u>"),
        ("`a*b*` et `` c`d ``", "`a\\*b\\*` et `c\\`d`"),
        (
            "[un **mot**](https://a.test/b_c)",
            "[un **mot**](https://a.test/b_c)",
        ),
        (
            "<https://a.test/_b_>",
            "[https://a.test/_b_](https://a.test/_b_)",
        ),
    ] {
        let expected = crate::tools::notepad::domain::written_test::lines(expected);
        assert_eq!(lines(source), expected, "{source}");
    }
    // Ce qui n'est pas une marque, ou n'a pas d'équivalent ici, reste écrit pareil.
    for text in [
        "un_nom_long et nom__de__variable",
        "2 * 3 * 4",
        "rm *.log *.txt",
        "~un~ ** vide **",
        "**jamais fermé",
        "![une _image_](https://a.test/b.png)",
        "[relatif](./un_autre_fichier.md)",
        "<img alt=\"un *mot*\">",
        "| **a** | b |",
        "1. un",
        "C:\\temp",
    ] {
        let found = &lines(text)[0];
        assert_eq!(found.text(), text);
        assert!(
            found.parts().all(|part| part.style == Style::default()),
            "{text}"
        );
    }
    assert_eq!(lines("\\*un\\* \\# \\\\")[0].text(), "*un* # \\");
}

// Du code en retrait n'a pas de marque. Une puce sous une puce n'en est pas.
#[test]
fn indented_code_stays_as_it_is() {
    let found = lines("texte\n\n    __init__ = *args\n        x");
    let texts: Vec<_> = found.iter().map(|line| line.text()).collect();
    assert_eq!(texts, ["texte", "", "    __init__ = *args", "        x"]);
    let quoted = lines("> ```\n> __a__\n> ```\n> __b__");
    let texts: Vec<_> = quoted.iter().map(|line| line.text()).collect();
    assert_eq!(texts, ["```", "__a__", "```", "b"]);
}

// RG-440, RG-428 : une note sans accordéon, exportée puis collée, revient telle quelle.
#[test]
fn an_exported_note_is_read_back() {
    let body = "\
<s:h1>Un</s>

du **gras *et* suite** et <u>souligné</u>

- un `code`
  - [x] ~~deux~~ [ici](https://a.test/b_\\(c\\))
- \\*trois\\*

> cité

```java
int a_b_ = 1;
```
";
    let lines_before = crate::tools::notepad::domain::written_test::lines(body);
    let text = export::write("a", &lines_before, ExportFormat::Markdown);
    let found = result(text.trim_end());
    // RG-538 : un titre compris.
    assert_eq!(found, body);
}

// Des notes au hasard : jamais d'arrêt, et chaque ligne a sa place.
#[test]
fn random_text_is_read_without_harm() {
    let mut random = Random::new();
    for _ in 0..3000 {
        let count = 1 + random.below(12);
        let mut text = String::new();
        for _ in 0..count {
            text.push_str(PIECES[random.below(PIECES.len())]);
            if random.below(4) == 0 {
                text.push('\n');
            }
        }
        let elements = read(&text);
        let mut next = 0;
        let mut found = Vec::new();
        for element in elements {
            assert_eq!(element.source.start, next, "{text:?}");
            next = element.source.end;
            found.extend(element.lines.into_iter().map(Arc::new));
        }
        assert_eq!(next, text.split('\n').count(), "{text:?}");
        let mut settled = found.clone();
        outline::settle(None, &mut settled);
        assert_eq!(settled, found, "{text:?}");
    }
}
