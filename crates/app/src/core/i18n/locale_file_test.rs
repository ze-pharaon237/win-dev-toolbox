crate::locale_texts! {
struct Sample {
    title: String,
    days: [String; 2],
}
}

fn error(source: &str) -> String {
    let error = parse(source).err().expect("a refused file");
    error.to_string()
}

#[test]
fn each_text_goes_to_its_field() {
    let texts = parse("days = [\"a\", \"b\"]\ntitle = \"c\"\n").expect("a valid file");
    assert_eq!(texts.title, "c");
    assert_eq!(texts.days, ["a", "b"]);
}

// RG-60 : absent, en trop, ou d'un autre type. L'erreur donne le nom du texte.
#[test]
fn a_wrong_file_is_refused() {
    assert!(error("title = \"c\"\n").contains("missing text: days"));
    let extra = error("days = [\"a\", \"b\"]\ntitle = \"c\"\ntitel = \"d\"\n");
    assert!(extra.contains("unknown text: titel"), "{extra}");
    assert!(parse("days = [\"a\"]\ntitle = \"c\"\n").is_err());
    assert!(parse("days = [\"a\", \"b\"]\ntitle = 1\n").is_err());
    assert!(parse("title =").is_err());
}
