use super::*;

// RG-442 : les valeurs restent écrites comme elles l'étaient, dans le même ordre.
#[test]
fn a_json_is_laid_out() {
    let source = r#"{"z":1.50,"a":[1,2e3 , {}, [ ]],"t":"a: {\"b\", \\","é":null}"#;
    let expected = r#"{
  "z": 1.50,
  "a": [
    1,
    2e3,
    {},
    []
  ],
  "t": "a: {\"b\", \\",
  "é": null
}"#;
    assert_eq!(format(source, "  "), Ok(expected.to_owned()));
    // Une seconde fois : rien ne change.
    assert_eq!(format(expected, "  "), Ok(expected.to_owned()));
    assert_eq!(format("[1]", "\t"), Ok("[\n\t1\n]".to_owned()));
    assert_eq!(format(" 12 ", "  "), Ok("12".to_owned()));
}

#[test]
fn an_incorrect_json_gives_its_line() {
    for (source, line) in [
        ("{\n\"a\": 1,\n}", 3),
        ("{\"a\": 1 // non\n}", 1),
        ("[1] [2]", 1),
    ] {
        assert_eq!(format(source, "  "), Err(line), "{source}");
    }
    assert!(format("", "  ").is_err());
}
