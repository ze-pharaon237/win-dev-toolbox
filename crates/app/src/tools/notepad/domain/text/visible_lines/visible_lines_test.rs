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
}

// RG-674 : le curseur va partout dans un long bloc. RG-671 : sa hauteur, ou celle du réglage.
#[test]
fn a_long_block_hides_nothing_from_the_cursor() {
    let text = format!("```java lines=5\n{}```\nfin\n", "x\n".repeat(50));
    let long = lines(&text);
    assert_eq!(walk(&long).len(), 51);
    assert_eq!(
        block_height(&long, 0, BlockHeight::new(50)),
        BlockHeight::new(5)
    );
    let long = lines(&text.replace(" lines=5", ""));
    assert_eq!(
        block_height(&long, 0, BlockHeight::new(50)),
        BlockHeight::new(50)
    );
}
