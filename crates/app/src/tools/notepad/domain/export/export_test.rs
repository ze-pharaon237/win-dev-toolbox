use super::*;
use crate::tools::notepad::domain::written_test::lines;

const NOTE: &str = "\
<details open date=2026-12-23><summary>Mercredi</summary>
- [ ] Voir [**le** suivi](https://a.test)
  ```java
return 1;
// fin
  ```
</details>
";

// RG-367, RG-429 : le texte, le retrait et les cases.
#[test]
fn a_text_file_keeps_the_text_and_its_structure() {
    let text = write("Journal", &lines(NOTE), ExportFormat::Text);
    let expected = "Mercredi\n  - [ ] Voir le suivi\n    return 1;\n    // fin\n";
    assert_eq!(text, expected);
}

// RG-367, RG-429 : le `.json` garde tout.
#[test]
fn a_json_file_keeps_everything() {
    let mut note = lines(NOTE);
    note.extend(lines(
        "<c:red><m:blue><s:h1>a</s></m></c> <u>b</u> *c* ~~d~~ `e`",
    ));
    let text = write("Journal", &note, ExportFormat::Json);
    let found: serde_json::Value = serde_json::from_str(&text).expect("a JSON");
    let expected = serde_json::json!({
        "format": "ngblays-note-export",
        "version": 2,
        "name": "Journal",
        "lines": [
            { "type": "accordion", "level": 0, "open": true, "date": "2026-12-23",
              "parts": [{ "text": "Mercredi" }] },
            { "type": "task", "level": 1, "done": false, "parts": [
                { "text": "Voir " },
                { "text": "le", "bold": true, "link": "https://a.test" },
                { "text": " suivi", "link": "https://a.test" },
            ] },
            { "type": "code", "level": 2, "language": "java", "code": "return 1;\n// fin" },
            { "type": "text", "level": 0, "parts": [
                { "text": "a", "color": "red", "highlight": "blue", "size": "h1" },
                { "text": " " },
                { "text": "b", "underline": true },
                { "text": " " },
                { "text": "c", "italic": true },
                { "text": " " },
                { "text": "d", "strike": true },
                { "text": " " },
                { "text": "e", "code": true },
            ] },
        ],
    });
    assert_eq!(found, expected);
}

// RG-538 : chaque taille a son nom. La taille normale n'est pas écrite.
#[test]
fn a_json_file_names_every_size() {
    for size in ["h1", "h2", "h3", "h4", "h5", "h6", "small"] {
        let note = lines(&format!("<s:{size}>a</s>"));
        let text = write("a", &note, ExportFormat::Json);
        let found: serde_json::Value = serde_json::from_str(&text).expect("a JSON");
        assert_eq!(found["lines"][0]["parts"][0]["size"], size);
    }
}

// RG-366 : une sélection au milieu d'un accordéon remonte au premier niveau.
#[test]
fn a_selection_starts_at_the_first_level() {
    let selected = lines(NOTE)[1..].to_vec();
    let markdown = write("a", &selected, ExportFormat::Markdown);
    assert!(
        markdown.starts_with("- [ ] Voir [**le** suivi]"),
        "{markdown}"
    );
    let text = write("a", &selected, ExportFormat::Text);
    assert!(
        text.starts_with("- [ ] Voir le suivi\n  return 1;"),
        "{text}"
    );
}
