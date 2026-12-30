use super::*;
use crate::tools::notepad::domain::written_test::{lines, written};

const NOTE: &str = "\
<details open><summary>Jour</summary>
- [ ] un **mot**
  - [x] deux
- trois
```
  code
```
</details>
";

// RG-327 : du texte simple dehors, tout retrouvé dedans, même après les fins de ligne de Windows.
#[test]
fn a_mixed_copy_keeps_everything_in_the_notepad() {
    let mut copied = CopiedText::default();
    let text = copied.keep(lines(NOTE));
    let expected = "Jour\n  - [ ] un mot\n    - [x] deux\n  - trois\n    code";
    assert_eq!(text, expected);
    for text in [text.clone(), text.replace('\n', "\r\n")] {
        assert_eq!(written(&copied.paste(&text, false)), NOTE);
    }
    // RG-393 : en texte brut, les marques deviennent du texte.
    let plain = copied.paste(&text, true);
    assert!(plain.iter().all(|line| *line.kind() == LineKind::Text));
    assert_eq!(plain[1].text(), "  - [ ] un mot");
}

// RG-328 : ce qui ressemble à une tâche mais vient d'ailleurs reste du texte.
#[test]
fn a_foreign_text_stays_plain() {
    let mut copied = CopiedText::default();
    copied.keep(lines("- [ ] un\n- [ ] deux\n"));
    for text in ["- [ ] un", "- [ ] un\n- [ ] autre", "- [x] un\n- [ ] deux"] {
        let pasted = copied.paste(text, false);
        assert!(pasted.iter().all(|line| *line.kind() == LineKind::Text));
    }
}

// Une partie de ligne n'est que du texte.
#[test]
fn a_part_of_a_line_has_no_mark() {
    let mut copied = CopiedText::default();
    assert_eq!(copied.keep(lines("- [ ] un\n")), "un");
    assert_eq!(written(&copied.paste("un", false)), "un\n");
}
