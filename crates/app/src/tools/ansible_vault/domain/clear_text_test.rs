use super::*;

fn round_trip(content: &str) -> ClearText {
    let clear = ClearText::from_content(content.to_owned());
    assert_eq!(clear.clone().into_content(), content, "{content:?}");
    clear
}

// RG-187, RG-188 : rien ne change sans modification, quelles que soient les fins de ligne.
#[test]
fn the_content_always_comes_back() {
    let windows = round_trip("un\r\ndeux\r\n");
    assert_eq!((&*windows.text, windows.is_crlf), ("un\ndeux\n", true));
    for content in [
        "",
        "un",
        "un\n",
        "un\r\ndeux\n",
        "un\rdeux\r\n",
        "\r",
        "\n\r\n",
    ] {
        let clear = round_trip(content);
        assert_eq!((&*clear.text, clear.is_crlf), (content, false));
    }
}

// RG-188 : une ligne ajoutée, tapée ou collée, suit les autres.
#[test]
fn added_lines_follow_the_others() {
    let clear = ClearText {
        text: "un\ndeux\r\ntrois\n".to_owned(),
        is_crlf: true,
    };
    assert_eq!(clear.into_content(), "un\r\ndeux\r\ntrois\r\n");
}

// RG-542 : un YAML ou un JSON a des couleurs, pas un mot de passe ni une phrase.
#[test]
fn a_password_has_no_structure() {
    for (expected, texts) in [
        (
            Structure::Yaml,
            &[
                "utilisateur: test\nmot: faux",
                "---\n# commentaire\n\ndb:\n  mot: faux",
                "- un\n- deux",
                "- nom: test",
                "\"un nom\": faux",
            ][..],
        ),
        (
            Structure::Json,
            &["{\n  \"mot\": \"faux\"\n}", "{\"mot\": 1}", "[1, 2]"],
        ),
        (
            Structure::None,
            &[
                "",
                "\n",
                "faux-mot-de-passe",
                "faux:mot",
                "faux:",
                "#faux",
                "{faux",
                "Une phrase entière : fausse",
                "deux\nlignes",
            ],
        ),
    ] {
        for text in texts {
            assert_eq!(Structure::of(text), expected, "{text:?}");
        }
    }
}
