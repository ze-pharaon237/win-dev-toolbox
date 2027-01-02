use chrono::NaiveDate;

use super::*;
use crate::core::code_colors::CodeLanguage;
use crate::tools::notepad::domain::{
    random_test::{PIECES, Random},
    text::{
        block_height::BlockHeight,
        code_indent::CodeIndent,
        line::Line,
        line_kind::{Accordion, CodeLine, LineKind},
        style::{Formatting, Highlight, Size, Style, TextColor},
    },
};

/// Assez pour tomber sur tous les cas, sans allonger `make check`.
const ROUNDS: usize = 4_000;

fn note(lines: impl IntoIterator<Item = Line>) -> Note {
    Note {
        name: "Journal".to_owned(),
        lines: lines.into_iter().map(Arc::new).collect(),
        ..Note::default()
    }
}

fn body(written: &str) -> &str {
    let (_, body) = written.split_once("\n---\n").expect("a header");
    body
}

fn random_note(random: &mut Random) -> Note {
    let count = 1 + random.below(8);
    Note {
        name: "Journal".to_owned(),
        lines: random.lines(count),
        ..Note::default()
    }
}

// RG-377 : relu à l'identique, même avec les fins de ligne et la marque de début de Windows.
#[test]
fn any_text_is_read_back_unchanged() {
    let mut random = Random::new();
    for round in 0..ROUNDS {
        let note = random_note(&mut random);
        let written = write_clear(&note);
        let windows = format!("\u{feff}{}", written.replace('\n', "\r\n"));
        for source in [&written, &windows] {
            let found = read(source.as_bytes());
            assert_eq!(found.as_ref(), Ok(&note), "round {round}:\n{written}");
        }
    }
}

// RG-359 : un fichier modifié à la main n'importe comment ne fait rien planter, et ce qui a été lu une
// fois est ensuite relu à l'identique.
#[test]
fn a_damaged_file_never_crashes() {
    let mut random = Random::new();
    for round in 0..ROUNDS {
        let mut source = write_clear(&random_note(&mut random));
        for _ in 0..1 + random.below(5) {
            let at = random.place(&source);
            if random.below(2) == 0 {
                source.insert_str(at, random.pick(&PIECES));
            } else if at < source.len() {
                source.remove(at);
            }
        }
        if let Ok(note) = read(source.as_bytes()) {
            let again = read(write_clear(&note).as_bytes());
            assert_eq!(again, Ok(note), "round {round}:\n{source}");
        }
    }
}

// Le fichier reste lisible : un `\` seulement là où il sert.
#[test]
fn ordinary_text_is_written_as_it_is() {
    for (text, written) in [
        ("sauver_base.sh", "sauver_base.sh"),
        ("C:\\temp", "C:\\temp"),
        ("~/dossier", "~/dossier"),
        ("a < b", "a < b"),
        ("Vec<T>", "Vec<T>"),
        ("[INFO]", "[INFO]"),
        ("2 * 3", "2 \\* 3"),
        ("- mot", "\\- mot"),
        ("- [ ] mot", "\\- [ ] mot"),
        ("  mot", "\\  mot"),
        ("<c:red>", "\\<c:red>"),
        ("</details>", "\\</details>"),
        ("```", "\\`\\`\\`"),
    ] {
        let source = write_clear(&note([Line::plain(text)]));
        assert_eq!(body(&source), format!("{written}\n"), "{text}");
    }
}

#[test]
fn each_style_has_its_mark() {
    let color = Formatting::Color(Some(TextColor::Orange));
    let highlight = Formatting::Highlight(Some(Highlight::Yellow));
    for (formatting, written) in [
        (Formatting::Bold, "un **mot**"),
        (Formatting::Italic, "un *mot*"),
        (Formatting::Underline, "un <u>mot</u>"),
        (Formatting::Strike, "un ~~mot~~"),
        (Formatting::Code, "un `mot`"),
        (color, "un <c:orange>mot</c>"),
        (highlight, "un <m:yellow>mot</m>"),
        (Formatting::Size(Size::H1), "un <s:h1>mot</s>"),
        (Formatting::Size(Size::H6), "un <s:h6>mot</s>"),
        (Formatting::Size(Size::Small), "un <s:small>mot</s>"),
    ] {
        let mut line = Line::plain("un ");
        line.push("mot", formatting.put(Style::default()));
        assert_eq!(body(&write_clear(&note([line]))), format!("{written}\n"));
    }
}

// RG-359 : une balise inconnue s'affiche comme du texte et reste telle quelle dans le fichier.
#[test]
fn an_unknown_tag_is_only_text() {
    let source = "ngblays-note: 1\nname: Journal\n---\n<c:violet>un</c> <img src=x>\n";
    let read_note = read(source.as_bytes()).expect("a note");
    assert_eq!(read_note.lines[0].text(), "<c:violet>un <img src=x>");
    let written = write_clear(&read_note);
    assert!(written.contains("<c:violet>un"));
    assert!(written.contains("<img src=x>"));
}

#[test]
fn a_file_that_is_not_a_note_is_refused() {
    for source in [
        "",
        "bonjour",
        "ngblays-note: un\n---\n",
        "ngblays-note: 1\n",
    ] {
        let found = read(source.as_bytes());
        assert_eq!(found, Err(FormatError::NotANote), "{source:?}");
    }
    assert_eq!(read(&[0xff, 0xfe, 0]), Err(FormatError::NotANote));
    let newer = read(b"ngblays-note: 6\nname: a\n---\n");
    assert_eq!(newer, Err(FormatError::Newer));
}

/// L'exemple de la fiche, avec un accordéon sous une tâche et du code qui contient du code.
const EXAMPLE: &str = "\
<details open date=2026-12-23><summary><c:blue>Mercredi 23</c> décembre 2026</summary>
La version **1.4.2** est prête.
- [ ] Vérifier la sauvegarde
  - [x] Base de test
    <details><summary>Détails</summary>
    </details>
  - puce
```java
return charger(cle, 600);
```
````
```
  </details>
````
</details>
- 
- [ ] 
- \\[ ] une puce
> une citation
> 
\\> du texte
fin
";

// RG-333, RG-337, RG-341, RG-378 : chaque type de ligne, son niveau et ce qu'il retient.
#[test]
fn every_kind_of_line_is_written_and_read() {
    let source = format!("ngblays-note: 5\nname: Journal\n---\n{EXAMPLE}");
    let found = read(source.as_bytes()).expect("a note");
    let date = NaiveDate::from_ymd_opt(2026, 12, 23);
    let code = |language: Option<&str>, starts_block| {
        LineKind::Code(CodeLine {
            language: language.map(Arc::from),
            starts_block,
            ..CodeLine::default()
        })
    };
    let accordion = |is_open, date| LineKind::Accordion(Accordion { is_open, date });
    let done = LineKind::Task { is_done: true };
    let expected = [
        (0, accordion(true, date), "Mercredi 23 décembre 2026"),
        (1, LineKind::Text, "La version 1.4.2 est prête."),
        (1, LineKind::TASK, "Vérifier la sauvegarde"),
        (2, done, "Base de test"),
        (3, accordion(false, None), "Détails"),
        (2, LineKind::Bullet, "puce"),
        (1, code(Some("java"), true), "return charger(cle, 600);"),
        (1, code(None, true), "```"),
        (1, code(None, false), "  </details>"),
        (0, LineKind::Bullet, ""),
        (0, LineKind::TASK, ""),
        (0, LineKind::Bullet, "[ ] une puce"),
        (0, LineKind::Quote, "une citation"),
        (0, LineKind::Quote, ""),
        (0, LineKind::Text, "> du texte"),
        (0, LineKind::Text, "fin"),
    ];
    let lines = found.lines.iter();
    let lines: Vec<_> = lines
        .map(|line| (line.level(), line.kind().clone(), line.text()))
        .collect();
    assert_eq!(lines, expected);
    assert_eq!(write_clear(&found), source);
}

// Un éditeur enlève souvent les espaces en fin de ligne. Et un fichier coupé garde ce qu'il a.
#[test]
fn a_file_changed_by_hand_is_understood() {
    for (source, expected) in [
        ("-\n- [ ]\n- [x]\n", "- \n- [ ] \n- [x] \n"),
        ("```java\nun\n", "```java\nun\n```\n"),
        ("```\n```\n", "```\n\n```\n"),
        (
            "<details><summary>a</summary>\nb\n",
            "<details><summary>a</summary>\nb\n</details>\n",
        ),
        // Rien ne contient ces lignes.
        ("    mot\n", "\\    mot\n"),
        ("</details>\n", "\\</details>\n"),
        (
            "<details class=a><summary>b</summary>\n",
            "\\<details class=a>\\<summary>b\\</summary>\n",
        ),
        (
            "<details date=2026-13-45><summary>b</summary>\n",
            "\\<details date=2026-13-45>\\<summary>b\\</summary>\n",
        ),
    ] {
        let file = format!("ngblays-note: 1\nname: a\n---\n{source}");
        let found = read(file.as_bytes()).expect("a note");
        assert_eq!(body(&write_clear(&found)), expected, "{source}");
    }
}

#[test]
fn an_empty_note_has_one_line() {
    let found = read(b"ngblays-note: 1\nname: a\n---\n").expect("a note");
    assert_eq!(found.lines, vec![Arc::new(Line::default())]);
}

// RG-348, RG-359 : un lien, et ce qui y ressemble seulement.
#[test]
fn a_link_is_read() {
    for (source, text, address) in [
        (
            "a [**b** c](https://a.test/d_(e)) f",
            "a b c f",
            Some("https://a.test/d_(e)"),
        ),
        ("[[a](https://a.test)", "[a", Some("https://a.test")),
        ("[a](mot)", "[a](mot)", None),
        ("[](https://a.test)", "[](https://a.test)", None),
        ("[a](https://a.test", "[a](https://a.test", None),
        ("\\[a](https://a.test)", "[a](https://a.test)", None),
    ] {
        let file = format!("ngblays-note: 1\nname: a\n---\n{source}\n");
        let found = read(file.as_bytes()).expect("a note");
        let line = &found.lines[0];
        assert_eq!(line.text(), text, "{source}");
        let link = line.parts().find_map(|part| part.link);
        assert_eq!(link.map(|link| &**link), address, "{source}");
    }
}

// RG-381, RG-438 : en version 1, « > » était un texte. Il le reste une fois la note réécrite.
#[test]
fn an_older_note_keeps_its_text() {
    let old = read(b"ngblays-note: 1\nname: a\n---\n> un\n__b__ _c_\n").expect("a note");
    let texts = |note: &Note| -> Vec<_> {
        let lines = note.lines.iter();
        lines
            .map(|line| (line.kind().clone(), line.text().to_owned()))
            .collect()
    };
    assert_eq!(
        texts(&old),
        ["> un", "__b__ _c_"].map(|text| (LineKind::Text, text.to_owned()))
    );
    let written = write_clear(&old);
    assert!(written.starts_with("ngblays-note: 5\n"));
    assert!(written.contains("\\> un\n"));
    let again = read(written.as_bytes()).expect("a note");
    assert_eq!(texts(&again), texts(&old));
}

// RG-521 : les deux titres de la version 2, au nouveau format une fois la note réécrite.
#[test]
fn the_two_older_titles_become_h1_and_h2() {
    let old =
        b"ngblays-note: 2\nname: a\n---\n<s:title>un</s> <s:large>deux</s> <s:small>trois</s>\n";
    let note = read(old).expect("a note");
    let sizes = note.lines[0].parts().map(|part| part.style.size);
    let normal = Size::Normal;
    assert_eq!(
        sizes.collect::<Vec<_>>(),
        [Size::H1, normal, Size::H2, normal, Size::Small]
    );
    let expected = "<s:h1>un</s> <s:h2>deux</s> <s:small>trois</s>\n";
    assert_eq!(body(&write_clear(&note)), expected);
}

// fix-0017 : le temps d'écriture suit la taille du bloc de code, et non son carré.
#[test]
fn a_huge_code_block_is_written_quickly() {
    let code = "  \"id\": 1,\n".repeat(150_000);
    let source = format!("avant\n```json\n{code}```\naprès");
    let lines = crate::tools::notepad::domain::written_test::lines(&source);
    let mut out = String::new();
    let begun = std::time::Instant::now();
    write_lines(&mut out, &lines);
    let elapsed = begun.elapsed();
    assert_eq!(out.trim_end(), source);
    // Quelques millisecondes en temps normal : la marge couvre un PC très chargé.
    assert!(elapsed.as_secs() < 2, "{elapsed:?}");
}

// RG-684 : un titre de jour sans taille était affiché en H3. Il le devient vraiment, et seulement lui.
#[test]
fn an_older_day_keeps_its_look() {
    let body = "\
<details open date=2026-12-23><summary>Mercredi <s:h1>23</s></summary>
<details><summary>a</summary>
</details>
</details>
";
    let sizes = |version: u32| -> Vec<Vec<Size>> {
        let file = format!("ngblays-note: {version}\nname: a\n---\n{body}");
        let note = read(file.as_bytes()).expect("a note");
        let lines = note.lines.iter();
        lines
            .map(|line| line.runs().map(|(_, style)| style.size).collect())
            .collect()
    };
    for version in 1..=4 {
        let expected = [vec![Size::H3, Size::H1], vec![Size::Normal]];
        assert_eq!(sizes(version), expected, "{version}");
    }
    // « Normal » choisi depuis reste.
    assert_eq!(sizes(5), [vec![Size::Normal, Size::H1], vec![Size::Normal]]);
}

const DOCS: &str = include_str!("../../../../../../../../docs/bloc-notes/format-ngbmd.md");

/// Les exemples de la documentation, entre deux lignes d'accents graves.
fn documented_examples() -> Vec<String> {
    let mut examples = Vec::new();
    let mut lines = DOCS.lines();
    while let Some(line) = lines.next() {
        if let Some(fence) = line.strip_suffix("ngbmd")
            && fence.len() >= SHORTEST_FENCE
            && fence.bytes().all(|byte| byte == b'`')
        {
            let example = lines.by_ref().take_while(|line| *line != fence);
            examples.push(example.collect::<Vec<_>>().join("\n"));
        }
    }
    examples
}

// RG-359, RG-465 : chaque exemple de la documentation se lit sans erreur, et rien n'y reste une balise.
#[test]
fn the_documented_examples_are_read() {
    let examples = documented_examples();
    assert!(examples.len() > 10, "{}", examples.len());
    for example in examples {
        let body = if example.starts_with(HEADER) {
            assert!(read(example.as_bytes()).is_ok(), "{example}");
            body(&example)
        } else {
            &example
        };
        let (lines, problem) = read_source(body.lines());
        assert_eq!(problem, None, "{example}");
        for line in lines.iter().filter(|line| !line.kind().is_code()) {
            let text = line.text();
            assert!(!text.contains(['<', '`', '\\']), "{text}");
            assert!(!text.starts_with([' ', '>', '[', '#']), "{text}");
        }
    }
}

// La documentation cite toutes les valeurs du format, et sa version.
#[test]
fn the_documentation_lists_every_value() {
    let indents = CodeIndent::ALL.map(|indent| indent.written().to_owned());
    let heights = BlockHeight::ALL.map(|height| height.lines().to_string());
    let languages = CodeLanguage::ALL.into_iter();
    let languages = languages.filter_map(|language| language.written().map(str::to_owned));
    for value in languages.chain(indents).chain(heights) {
        assert!(DOCS.contains(&format!("`{value}`")), "{value}");
    }
    let values = |tag: &str| {
        let (_, part) = DOCS
            .split_once(&format!("`<{tag}:…>` … `</{tag}>`\n"))
            .expect("its own title");
        part.split("\n#").next().unwrap_or_default()
    };
    let colors = TextColor::ALL.map(|color| ("c", tags::color_name(color)));
    let highlights = Highlight::ALL.map(|highlight| ("m", tags::highlight_name(highlight)));
    let sizes = Size::ALL.into_iter().filter_map(Size::written_name);
    let sizes = sizes.map(|name| ("s", name));
    for (tag, name) in colors.into_iter().chain(highlights).chain(sizes) {
        assert!(
            values(tag).contains(&format!("| `{name}` |")),
            "{tag}:{name}"
        );
    }
    for word in [SOURCE, ENCRYPTED, NAME, HEADER, TAB, HEIGHT, REDUCES, DATE] {
        assert!(DOCS.contains(&format!("`{}", word.trim_end())), "{word}");
    }
    for protection in [
        Protection::Encrypted,
        Protection::Hello,
        Protection::Password,
    ] {
        let mark = protection.mark().expect("a mark");
        assert!(DOCS.contains(&format!("`{ENCRYPTED}{mark}`")), "{mark}");
    }
    assert!(DOCS.contains(&format!("`{HEADER}{VERSION}`")));
    assert!(DOCS.contains(&format!("\n| {VERSION} |")));
}

// Ce que la documentation dit des caractères à protéger.
#[test]
fn the_documented_escapes_are_right() {
    for (written, shown) in [
        ("2 \\* 3 et 4 \\* 5", "2 * 3 et 4 * 5"),
        ("2 * 3 et 4 * 5", "2  3 et 4  5"),
        ("`a*b*c`", "abc"),
        ("\\~\\~", "~~"),
        ("\\- un", "- un"),
        ("\\> un", "> un"),
        ("\\<u>, \\</details>", "<u>, </details>"),
        ("\\\\\\\\serveur\\partage", "\\\\serveur\\partage"),
        (
            "C:\\temp, #3, un_nom, ~5 et <div>",
            "C:\\temp, #3, un_nom, ~5 et <div>",
        ),
        (">> un", ">> un"),
        ("[] un", "[] un"),
        ("# un", "# un"),
    ] {
        let (lines, problem) = read_source([written].into_iter());
        assert_eq!((lines[0].text(), problem), (shown, None), "{written}");
        assert_eq!(*lines[0].kind(), LineKind::Text, "{written}");
    }
}
