use super::*;
use crate::tools::notepad::domain::written_test::lines;

const NOTE: &str = "\
- [ ] a
  - [ ] b
    - c
  - [ ] d
```
e
f
```
```
g
```
h
";

#[test]
fn an_element_takes_what_is_below_it() {
    let lines = lines(NOTE);
    for (line, expected) in [
        (0, 0..4),
        (1, 1..3),
        (2, 2..3),
        (4, 4..6),
        (5, 4..6),
        (6, 6..7),
    ] {
        assert_eq!(element(&lines, line), expected, "{line}");
    }
    assert_eq!(ancestors(&lines, 2).collect::<Vec<_>>(), [1, 0]);
    assert_eq!(ancestors(&lines, 3).collect::<Vec<_>>(), [0]);
    assert!(has_content(&lines, 1) && !has_content(&lines, 3));
}

// RG-385 : un voisin est dans le même conteneur.
#[test]
fn siblings_stay_in_their_container() {
    let lines = lines(NOTE);
    assert_eq!(previous_sibling(&lines, &(3..4)), Some(1..3));
    assert_eq!(previous_sibling(&lines, &(1..3)), None);
    assert_eq!(next_sibling(&lines, &(3..4)), None);
    assert_eq!(next_sibling(&lines, &(0..4)), Some(4..6));
    assert_eq!(next_sibling(&lines, &(4..6)), Some(6..7));
    assert_eq!(previous_sibling(&lines, &(6..7)), Some(4..6));
}

// Sans leur conteneur, des lignes remontent ensemble et gardent leur ordre.
#[test]
fn orphans_go_up_together() {
    let all = lines(NOTE);
    let mut below = all[1..].to_vec();
    assert_eq!(orphans(None, &below), 3);
    settle(None, &mut below);
    let levels: Vec<u8> = below.iter().map(|line| line.level()).collect();
    assert_eq!(levels, [0, 1, 0, 0, 0, 0, 0]);
    assert_eq!(orphans(None, &below), 0);
}
