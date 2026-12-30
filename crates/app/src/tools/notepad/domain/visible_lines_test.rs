use super::*;
use crate::tools::notepad::domain::written_test::lines;

fn walk(lines: &[Arc<Line>]) -> Vec<usize> {
    let mut found = vec![0];
    while let Some(line) = next(lines, found[found.len() - 1]) {
        found.push(line);
    }
    for pair in found.windows(2) {
        assert_eq!(previous(lines, pair[1]), Some(pair[0]));
    }
    found
}

// RG-337
#[test]
fn a_closed_accordion_hides_its_content() {
    let lines = lines(
        "a\n<details><summary>b</summary>\nc\n<details open><summary>d</summary>\ne\n</details>\n</details>\nf\n",
    );
    assert_eq!(walk(&lines), [0, 1, 5]);
    for line in [2, 3, 4] {
        assert_eq!(shown_instead(&lines, line), Some(1));
    }
    assert_eq!(shown_instead(&lines, 1), None);
    assert!(hides_content(&lines, 1) && !hides_content(&lines, 0));
}

// RG-344 : 20 lignes, puis 21.
#[test]
fn a_long_block_shows_twenty_lines() {
    for (count, shown) in [(20, 21), (21, 21), (500, 21)] {
        let lines = lines(&format!("```\n{}```\nfin\n", "x\n".repeat(count)));
        assert_eq!(walk(&lines).len(), shown, "{count}");
        assert_eq!(hides_content(&lines, 19), count > 20);
    }
}
