use super::*;

// RG-208 : sans guillemets seulement si le YAML d'Ansible y relit le même texte.
#[test]
fn quotes_are_used_only_when_needed() {
    for plain in ["valeur-fausse", "a", "chemin/faux.txt", "Yess", "v1.2_3"] {
        assert_eq!(write(plain), plain);
    }
    for quoted in [
        "",
        " a",
        "a ",
        "a b",
        "123",
        "1.5",
        "0x1f",
        "2026-12-29",
        "yes",
        "No",
        "TRUE",
        "null",
        "~",
        "a: b",
        "a #b",
        "#a",
        "- a",
        "-a",
        "[a]",
        "{a}",
        "&a",
        "*a",
        "!a",
        "|",
        ">",
        "%a",
        "@a",
        "`a",
        "'a'",
        ".inf",
        "été",
        "=",
    ] {
        assert_eq!(write(quoted), format!("\"{quoted}\""), "{quoted}");
    }
}

// RG-208 : ce qui ne peut pas être écrit tel quel.
#[test]
fn special_characters_are_escaped() {
    for (text, expected) in [
        ("a\"b\\c", r#""a\"b\\c""#),
        ("un\ndeux\r\n\t", r#""un\ndeux\r\n\t""#),
        ("\u{0}\u{1b}\u{7f}\u{85}\u{9f}", r#""\x00\x1b\x7f\x85\x9f""#),
        (
            "\u{2028}\u{2029}\u{feff}\u{ffff}",
            r#""\u2028\u2029\ufeff\uffff""#,
        ),
        ("\u{a0}日本😀", "\"\u{a0}日本😀\""),
    ] {
        assert_eq!(write(text), expected);
    }
}
