use super::*;
use crate::tools::notepad::domain::written_test::lines;

fn walk(lines: &[Arc<Line>], short: usize) -> Vec<usize> {
    let mut found = vec![0];
    while let Some(line) = next(lines, found[found.len() - 1], short) {
        found.push(line);
    }
    for pair in found.windows(2) {
        assert_eq!(previous(lines, pair[1], short), Some(pair[0]));
    }
    found
}

// RG-337
#[test]
fn a_closed_accordion_hides_its_content() {
    let lines = lines(
        "a\n<details><summary>b</summary>\nc\n<details open><summary>d</summary>\ne\n</details>\n</details>\nf\n",
    );
    assert_eq!(walk(&lines, SHORT_BLOCK), [0, 1, 5]);
    for line in [2, 3, 4] {
        assert_eq!(shown_instead(&lines, line, SHORT_BLOCK), Some(1));
    }
    assert_eq!(shown_instead(&lines, 1, SHORT_BLOCK), None);
    assert!(hides_content(&lines, 1, SHORT_BLOCK) && !hides_content(&lines, 0, SHORT_BLOCK));
}

// RG-344 : 20 lignes, puis 21. RG-434 : une autre longueur, puis aucune limite.
#[test]
fn a_long_block_is_cut() {
    for (short, count, shown) in [
        (20, 20, 20),
        (20, 21, 20),
        (20, 500, 20),
        (10, 21, 10),
        (usize::MAX, 500, 500),
    ] {
        let lines = lines(&format!("```\n{}```\nfin\n", "x\n".repeat(count)));
        assert_eq!(walk(&lines, short).len(), shown + 1, "{short} {count}");
        assert_eq!(hides_content(&lines, shown - 1, short), count > shown);
    }
}
