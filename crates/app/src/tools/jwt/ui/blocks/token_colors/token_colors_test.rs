use super::*;

/// Où finit chaque morceau, et combien de couleurs différentes.
fn found(text: &str) -> (Vec<usize>, usize) {
    let visuals = Visuals::dark();
    let pieces = pieces(&visuals, text);
    let mut colors: Vec<_> = pieces.iter().map(|(_, color)| color.to_array()).collect();
    colors.sort_unstable();
    colors.dedup();
    (pieces.iter().map(|(end, _)| *end).collect(), colors.len())
}

// RG-504 : signé, non signé, incomplet. Les points ont leur propre couleur.
#[test]
fn each_part_has_its_color() {
    assert_eq!(found("aaa.bb.c"), (vec![3, 4, 6, 7, 8], 4));
    assert_eq!(found("aaa.bb."), (vec![3, 4, 6, 7, 7], 4));
    assert_eq!(found("aaa.bb"), (vec![3, 4, 6], 3));
    assert_eq!(found("aaa."), (vec![3, 4, 4], 3));
    // Illisible, mais avec trois parties.
    assert_eq!(found("é é.*.?").1, 4);
}

// RG-504, RG-101
#[test]
fn a_text_that_is_not_a_signed_token_has_no_colors() {
    for text in ["", "aaa", "a.b.c.d", "a.b.c.d.e", "........"] {
        assert_eq!(found(text), (vec![], 0), "{text}");
    }
}
