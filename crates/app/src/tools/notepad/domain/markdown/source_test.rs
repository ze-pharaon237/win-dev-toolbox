use super::*;
use crate::tools::notepad::domain::{
    editing::Editing,
    markdown::note_format::Note,
    notes::outside_file::{FileFormat, Original},
    random_test::{PIECES, Random},
    text::block_height::BlockHeight,
    written_test::{lines, written},
};

fn note(text: &str) -> Source {
    Source::new(SourceFormat::Note, text.split('\n'))
}

/// La ligne de l'erreur, comme à l'écran, et ce que c'est.
fn problem(text: &str) -> Option<(usize, ProblemKind)> {
    let problem = note(text).read().1;
    problem.map(|problem| (problem.line + 1, problem.kind))
}

// RG-465 : chaque erreur de l'ADR 0048, à sa ligne.
#[test]
fn each_problem_is_found_on_its_line() {
    use ProblemKind::*;
    for (text, line, kind) in [
        ("a\n<details><summary>b</summary>\nc", 2, OpenAccordion),
        ("a\n</details>", 2, ExtraAccordionEnd),
        ("<details>\n<summary>a</summary>\n</details>", 1, NoTitle),
        ("<details open", 1, NoTitle),
        ("<details><summary>a\n</details>", 1, OpenTitle),
        (
            "<details date=2026-13-45><summary>a</summary>\n</details>",
            1,
            BadDate,
        ),
        (
            "<details class=a><summary>a</summary>\n</details>",
            1,
            UnknownWord,
        ),
        ("a\n\n<c:bleu>b</c>", 3, UnknownValue),
        ("<m:>a</m>", 1, UnknownValue),
        ("<s:normal>a</s>", 1, UnknownValue),
        ("<c:blue>a\nb</c>", 1, OpenTag),
        ("- [ ] <u>a", 1, OpenTag),
        ("a</u>", 1, ExtraTagEnd),
        ("<c:red>a</c></c>", 1, ExtraTagEnd),
        (
            "<details><summary><m:rose>a</summary>\n</details>",
            1,
            UnknownValue,
        ),
        ("a\n```java\nb", 2, OpenCode),
        // Il avale la fin de l'accordéon : c'est lui qu'il faut corriger.
        (
            "<details><summary>a</summary>\n```\nb\n</details>",
            2,
            OpenCode,
        ),
        // La première seulement.
        ("a</c>\n</details>\n```", 1, ExtraTagEnd),
    ] {
        assert_eq!(problem(text), Some((line, kind)), "{text}");
    }
}

// RG-359 : ce que l'appli ne connaît pas reste du texte, sans erreur.
#[test]
fn unknown_text_is_not_a_problem() {
    for text in [
        "",
        "<div>a</div>",
        "<details-menu>a",
        "** a",
        "`a",
        "~~a",
        "a < b",
        "<c:out value=1>",
        "<c>",
        "\\<c:bleu>",
        "\\</details>",
        "<c:red>a<c:blue>b</c>",
        "```\n</details>\n<c:bleu>\n```",
        "[a](mot)",
        "<details open date=2026-12-31><summary></summary>\n  </details>",
    ] {
        assert_eq!(problem(text), None, "{text}");
    }
}

// RG-464, RG-467 : l'appli n'écrit jamais d'erreur, et le source redonne la même note.
#[test]
fn the_source_of_a_note_gives_it_back() {
    let mut random = Random::new();
    for round in 0..2_500 {
        let count = 1 + random.below(8);
        let lines = random.lines(count);
        let source = Source::of_note(&lines);
        assert_eq!(
            source.read(),
            (lines, None),
            "round {round}:\n{}",
            source.text()
        );
    }
}

// RG-469 : avec une erreur, le fichier garde le source au caractère près. Sans, c'est une note ordinaire.
#[test]
fn a_broken_source_is_kept_as_it_is() {
    let mut random = Random::new();
    let mut broken = 0;
    for round in 0..2_500 {
        let count = 1 + random.below(5);
        let mut text = Source::of_note(&random.lines(count)).text();
        for _ in 0..random.below(4) {
            let at = random.place(&text);
            text.insert_str(at, random.pick(&PIECES));
        }
        let source = note(&text);
        let (lines, problem) = source.read();
        let file = note_format::write(&Note {
            name: "a".to_owned(),
            source: Some(source.clone()),
            ..Note::default()
        })
        .expect("written");
        let found = note_format::read(file.as_bytes()).expect("a note");
        assert_eq!(found.name, "a");
        assert_eq!(found.lines, lines, "round {round}:\n{text}");
        let kept = problem.map(|_| source);
        assert_eq!(found.source, kept, "round {round}:\n{text}");
        assert_eq!(file.contains("\nsource: note\n---\n"), problem.is_some());
        broken += usize::from(problem.is_some());
    }
    assert!((250..2250).contains(&broken), "{broken}");
}

// RG-381, RG-464 : une balise à la valeur inconnue, déjà dans une note, reste du texte dans son source.
#[test]
fn an_old_unknown_value_is_protected() {
    let source = Source::of_note(&lines("<c:violet>un\n"));
    assert_eq!(source.text(), "\\<c:violet>un");
    assert_eq!(source.read().1, None);
}

// RG-466 : une seule action, et rien du tout si rien n'a changé.
#[test]
fn a_changed_source_is_one_action() {
    let body = "un\n<details><summary>a</summary>\ndeux\n</details>\ntrois\n";
    let mut editing = Editing::new(lines(body));
    let revision = editing.revision();
    editing.apply_source(lines(body), None);
    assert_eq!(editing.revision(), revision);

    // Le curseur est sur une ligne qui se retrouve cachée : l'accordéon reste replié.
    editing.move_to(editing.text().end(), false);
    let new = "**un**\nzéro\n<details><summary>a</summary>\nquatre\ncinq\n</details>\n";
    editing.apply_source(lines(new), None);
    assert_eq!(written(editing.text().lines()), new);
    editing.undo();
    assert_eq!(written(editing.text().lines()), body);
    editing.redo();
    assert_eq!(written(editing.text().lines()), new);
}

// RG-344 : le source ne dit pas qu'un bloc est affiché en entier. Il le reste.
#[test]
fn an_expanded_block_stays_expanded() {
    let body = format!("```\n{}```\nfin\n", "a\n".repeat(30));
    let mut editing = Editing::new(lines(&body));
    editing.toggle_expanded(0);
    let kind = editing.text().line(0).kind().clone();
    editing.apply_source(lines(&body.replace("fin", "FIN")), None);
    assert_eq!(*editing.text().line(0).kind(), kind);
    assert_eq!(editing.text().line(30).text(), "FIN");
}

/// Un aller et retour dans le source d'un `.md`.
fn change(original: &Original, editing: &mut Editing, change: impl Fn(&str) -> String) {
    let from = editing.file_text().cloned();
    let before = original.markdown(editing.text().lines(), from.as_deref());
    let after = change(&before);
    let (lines, problem) = Source::of_markdown(&after).read();
    assert_eq!(problem, None);
    editing.apply_source(lines, Some([before, after].map(Arc::from)));
}

// RG-464, RG-466 : le texte exact d'un `.md`, même ce que la mise en forme ne montre pas.
#[test]
fn a_markdown_file_keeps_its_exact_text() {
    let text = "Titre\n=====\n\n* __un__\n+ deux\n<details>\n";
    let original = Original::read(text.as_bytes()).expect("some text");
    let mut editing = Editing::new(original.lines(FileFormat::Markdown));
    editing.keep_to_markdown();
    let exact = |editing: &Editing| {
        let from = editing.file_text().map(|text| &**text);
        original.markdown(editing.text().lines(), from)
    };
    assert_eq!(exact(&editing), text);
    // `*` et `-` donnent la même puce : seul le fichier change.
    change(&original, &mut editing, |text| text.replace("* __", "- __"));
    let once = text.replace("* __", "- __");
    assert_eq!(exact(&editing), once);
    change(&original, &mut editing, |text| {
        text.replace("deux", "_trois_")
    });
    let twice = once.replace("deux", "_trois_");
    assert_eq!(exact(&editing), twice);
    editing.undo();
    assert_eq!(exact(&editing), once);
    editing.undo();
    assert_eq!(exact(&editing), text);
    editing.redo();
    editing.redo();
    assert_eq!(exact(&editing), twice);
}

// RG-673, RG-676 : les choix d'un bloc ne changent pas un `.md`, et modifier son source les garde.
#[test]
fn the_choices_of_a_block_do_not_change_a_markdown_file() {
    let text = "~~~java\na\nb\n~~~\nfin\n";
    let original = Original::read(text.as_bytes()).expect("some text");
    let mut editing = Editing::new(original.lines(FileFormat::Markdown));
    editing.keep_to_markdown();
    editing.set_block_height(0, BlockHeight::new(3));
    editing.set_reducing(0, true);
    let kind = editing.text().line(0).kind().clone();
    assert_eq!(original.markdown(editing.text().lines(), None), text);
    change(&original, &mut editing, |text| text.replace("fin", "FIN"));
    assert_eq!(*editing.text().line(0).kind(), kind);
}
