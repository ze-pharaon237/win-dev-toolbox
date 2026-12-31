use super::*;

fn checked(text: &str) -> Checked {
    check(text, &Cancel::default()).expect("not cancelled")
}

fn formatted(text: &str) -> String {
    pretty(text, &Cancel::default())
        .expect("not cancelled")
        .expect("reasonable size")
}

fn inspected(text: &str) -> Findings {
    assert!(!matches!(checked(text), Checked::Invalid(_)), "{text}");
    inspect(text, &["exp", "alg"], &Cancel::default()).expect("not cancelled")
}

// RG-93 : la ligne et la colonne, à partir de 1. La colonne compte des caractères, pas des octets.
#[test]
fn an_error_gives_its_line_and_column() {
    let at = |line, column| Checked::Invalid(Position { line, column });
    assert_eq!(checked("{\"a\": x}"), at(1, 7));
    assert_eq!(checked("{\n  \"é\": x\n}"), at(2, 8));
    assert_eq!(checked("{\"a\": 1} x"), at(1, 10));
    for wrong in ["", "{", "{\"a\": 1,}", "{'a': 1}", "{\"a\": \"\n\"}", "nul"] {
        assert!(matches!(checked(wrong), Checked::Invalid(_)), "{wrong}");
    }
}

#[test]
fn an_object_is_told_from_other_json() {
    assert_eq!(checked(" {\"a\": [1, {}]} "), Checked::Object);
    for other in ["[1]", "\"{\"", "12", "null"] {
        assert_eq!(checked(other), Checked::Other, "{other}");
    }
}

// RG-70, RG-94 : ordre, grands nombres, écriture des nombres, échappements et doublons ne bougent pas.
#[test]
fn formatting_keeps_every_value_as_written() {
    let source = r#"{"b":123456789012345678901234567890,"a":1.0,"a":1e400,"t":"\u00e9 \" , : {","l":[1,[],{}],"o":{"n":null}}"#;
    let expected = r#"{
  "b": 123456789012345678901234567890,
  "a": 1.0,
  "a": 1e400,
  "t": "\u00e9 \" , : {",
  "l": [
    1,
    [],
    {}
  ],
  "o": {
    "n": null
  }
}"#;
    assert_eq!(formatted(source), expected);
    // Déjà en forme, rien ne change. Et la forme courte redonne le texte de départ.
    assert_eq!(formatted(expected), expected);
    assert_eq!(compact(expected, &Cancel::default()), Ok(source.to_owned()));
    // fix-0016 : la taille annoncée est celle de la forme courte, quelle que soit la mise en forme.
    for text in [source, expected] {
        assert_eq!(inspected(text).compact_size, source.len());
    }
}

// Des milliers de listes imbriquées donneraient des gigaoctets d'indentation.
#[test]
fn a_huge_result_is_refused() {
    let deep = "[".repeat(50_000) + &"]".repeat(50_000);
    assert_eq!(checked(&deep), Checked::Other);
    assert_eq!(pretty(&deep, &Cancel::default()), Ok(None));
    assert_eq!(
        inspected(&deep),
        Findings {
            compact_size: deep.len(),
            ..Findings::default()
        }
    );
}

// RG-71 : au même niveau seulement, même avec une autre écriture du nom.
#[test]
fn a_duplicate_is_found_at_its_level() {
    assert_eq!(inspected("{\n\"a\": 1,\n\"a\": 2}").duplicate, Some((2, 3)));
    let nested = "{\"l\": [{\"x\": 1,\n\"\\u0078\": 2}]}";
    assert_eq!(inspected(nested).duplicate, Some((1, 2)));
    // Même nom à deux niveaux, dans deux objets voisins, ou comme valeur.
    for fine in [
        r#"{"a": {"a": 1}, "b": {"a": 1}}"#,
        r#"[{"a": 1}, {"a": 1}]"#,
        r#"{"a": "a", "b": ["a", "a"]}"#,
    ] {
        assert_eq!(inspected(fine).duplicate, None, "{fine}");
    }
}

#[test]
fn wanted_members_are_found_on_the_first_level_only() {
    let text = "{\n  \"exp\": 12,\n  \"o\": {\"exp\": 13},\n  \"alg\": {\"exp\": 14},\n  \"exp\": \"x\"\n}";
    let member = |name, line, value: &str| Member {
        name,
        line,
        value: value.to_owned(),
    };
    let expected = [
        member("exp", 2, "12"),
        member("alg", 4, ""),
        member("exp", 5, "\"x\""),
    ];
    assert_eq!(inspected(text).members, expected);
    assert_eq!(inspected("[\"exp\", 1]").members, []);
}

// RG-145 : chaque étape s'arrête, au plus tard après quelques milliers d'éléments.
#[test]
fn cancelled_steps_stop() {
    let cancel = crate::core::worker::cancelled();
    let long = format!("[{}1]", "1,".repeat(2 * STEP));
    assert_eq!(check(&long, &cancel), Err(Cancelled));
    assert_eq!(pretty(&long, &cancel), Err(Cancelled));
    assert_eq!(compact(&long, &cancel), Err(Cancelled));
    assert_eq!(inspect(&long, &[], &cancel), Err(Cancelled));
}

fn set(text: &str, name: &str, value: &str) -> String {
    set_member(text, name, value, &Cancel::default()).expect("not cancelled")
}

// RG-90, RG-126 : seule la valeur change. Le reste est identique, espaces compris.
#[test]
fn setting_a_member_leaves_the_rest_alone() {
    for (before, after) in [
        ("{}", "{\"exp\":7}"),
        ("{ }", "{ \"exp\":7}"),
        ("{\"a\":1}", "{\"a\":1,\"exp\":7}"),
        ("{ \"exp\" : 1e400 , \"b\":2 }", "{ \"exp\" : 7 , \"b\":2 }"),
        ("{\"exp\":{\"exp\":[1,{}]},\"b\":2}", "{\"exp\":7,\"b\":2}"),
        ("{\"exp\":[],\"b\":\"é\"}", "{\"exp\":7,\"b\":\"é\"}"),
        // Un champ du même nom, plus profond, ou une valeur qui porte ce nom.
        ("{\"o\":{\"exp\":1}}", "{\"o\":{\"exp\":1},\"exp\":7}"),
        (
            "{\"a\":\"exp\",\"b\":1}",
            "{\"a\":\"exp\",\"b\":1,\"exp\":7}",
        ),
        ("{\"l\":[\"exp\",1]}", "{\"l\":[\"exp\",1],\"exp\":7}"),
        // RG-71 : en double, le dernier compte.
        ("{\"exp\":1,\"exp\":2}", "{\"exp\":1,\"exp\":7}"),
        ("{\"e\\u0078p\":1}", "{\"e\\u0078p\":7}"),
    ] {
        assert_eq!(set(before, "exp", "7"), after, "{before}");
    }
}
