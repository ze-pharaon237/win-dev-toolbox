use super::*;

/// Chaque caractère visible, dans un sens puis dans l'autre.
fn assert_letters(parts: &[&str]) {
    let text = parts.concat();
    let mut at = 0;
    for part in parts {
        assert_eq!(next(&text, at), at + part.len(), "{part:?}");
        assert_eq!(previous(&text, at + part.len()), at, "{part:?}");
        at += part.len();
    }
    assert_eq!(next(&text, at), at);
    assert_eq!(previous(&text, 0), 0);
}

#[test]
fn a_letter_is_what_the_eye_sees() {
    assert_letters(&[
        "a",
        "é",
        "e\u{301}",
        "ñ",
        "😀",
        "👩\u{200d}💻",
        "👍\u{1f3fd}",
        "b",
    ]);
    assert_letters(&["🇫🇷", "a"]);
}

#[test]
fn words_are_followed_like_in_windows() {
    let text = "le chat_noir, là";
    assert_eq!(next_word(text, 0), 3);
    assert_eq!(next_word(text, 3), 12);
    assert_eq!(next_word(text, 12), 14);
    assert_eq!(previous_word(text, 14), 12);
    assert_eq!(previous_word(text, 12), 3);
    assert_eq!(previous_word(text, 2), 0);
}

// RG-324
#[test]
fn a_double_click_takes_the_whole_word() {
    let text = "déjà vu, ok";
    assert_eq!(&text[word_around(text, 3)], "déjà");
    assert_eq!(&text[word_around(text, 0)], "déjà");
    assert_eq!(&text[word_around(text, text.len())], "ok");
    assert_eq!(word_around("", 0), 0..0);
}
