use super::*;

// RG-632 : une fin de ligne de Windows ne se coupe pas en deux, et un mot reste dans sa ligne.
#[test]
fn the_cursor_moves_by_letter_and_by_word() {
    let text = "un é\r\n  deux";
    assert_eq!(after(text, 3, Reach::Letter), 5);
    assert_eq!(after(text, 5, Reach::Letter), 7);
    assert_eq!(after(text, 5, Reach::Word), 7);
    assert_eq!(before(text, 7, Reach::Letter), 5);
    assert_eq!(before(text, 7, Reach::Word), 5);
    assert_eq!(after(text, 0, Reach::Word), 3);
    assert_eq!(after(text, 3, Reach::Word), 5);
    assert_eq!(before(text, text.len(), Reach::Word), 9);
    assert_eq!(after(text, text.len(), Reach::Word), text.len());
    assert_eq!(before(text, 0, Reach::Letter), 0);
}

#[test]
fn a_line_and_a_word_are_found_around_a_place() {
    let text = "un deux\r\ntrois";
    assert_eq!(line_around(text, 4), 0..7);
    assert_eq!(line_around(text, 9), 9..14);
    assert_eq!(word_around(text, 4), 3..7);
    assert_eq!(word_around(text, 14), 9..14);
}

#[test]
fn a_replaced_text_keeps_the_selection_inside() {
    let mut selection = Selection {
        origin: 9,
        cursor: 1,
    };
    selection.stay_inside("é");
    assert_eq!((selection.origin, selection.cursor), (2, 0));
}
