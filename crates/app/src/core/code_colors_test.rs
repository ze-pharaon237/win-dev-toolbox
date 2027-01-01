use super::*;
use crate::test_bench::{PIECES, Random};

/// Les morceaux de ces lignes qui sont `wanted`. Des morceaux voisins n'en font qu'un.
fn tokens(language: &str, code: &str, wanted: CodeToken) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut carried = Carried::default();
    for line in code.lines() {
        let (mut at, mut was_wanted) = (0, false);
        carried = read_line(Some(language), line, &carried, |end, token| {
            let part = &line[at..end];
            assert!(!part.is_empty() || line.is_empty());
            if token == wanted {
                match found.last_mut().filter(|_| was_wanted) {
                    Some(last) => last.push_str(part),
                    None => found.push(part.to_owned()),
                }
            }
            was_wanted = token == wanted;
            at = end;
        });
        assert_eq!(at, line.len());
    }
    found
}

const JAVA: &str = r#"/* Lit la
 * réponse */
public Reponse lire(String cle) { // jusqu'ici
    if (n != 600L) return charger("a \" b", 'c');
}"#;

// RG-343 : ce que je dois reconnaître dans chaque langage courant.
#[test]
fn each_language_has_its_colors() {
    use CodeToken::{Comment, Function, Key, Keyword, Number, Text};
    for (language, code, token, expected) in [
        ("java", JAVA, Comment, "// jusqu'ici"),
        ("java", JAVA, Comment, " * réponse */"),
        ("java", JAVA, Keyword, "return"),
        ("java", JAVA, Text, "'c'"),
        ("java", JAVA, Number, "600L"),
        ("java", JAVA, Function, "lire"),
        ("javascript", "const a = `un\ndeux`;", Text, "deux`"),
        ("typescript", "const a = 12;", Keyword, "const"),
        (
            "shell",
            "for f in *; do echo \"$f\"; done # fin",
            Comment,
            "# fin",
        ),
        ("shell", "for f in *; do a; done", Keyword, "for"),
        ("json", r#"{ "nom": "a:b", "age": 12 }"#, Key, "\"nom\""),
        ("json", r#"{ "nom": "a:b", "age": 12 }"#, Text, "\"a:b\""),
        ("json", r#"{ "nom": "a:b", "age": 12 }"#, Number, "12"),
        ("yaml", "nom: 'texte' # fin", Key, "nom"),
        ("yaml", "nom: 'texte' # fin", Text, "'texte'"),
        ("yaml", "nom: 'texte' # fin", Comment, "# fin"),
        ("python", "def lire(a):\n    return 1", Function, "lire"),
        ("sql", "SELECT a FROM b -- fin", Keyword, "SELECT"),
        ("xml", "<a b=\"c\">d</a>", Key, "a"),
        ("html", "<p class=\"c\">d</p>", Text, "\"c\""),
        ("rust", "fn lire() {}", Keyword, "fn"),
        ("css", "a { color: red; }", Key, "color"),
        ("diff", "+ajout", Text, "+ajout"),
        // Absent du menu, mais connu de `syntect`.
        ("haskell", "-- fin", Comment, "-- fin"),
    ] {
        let found = tokens(language, code, token);
        assert!(
            found.iter().any(|part| part == expected),
            "{language} {expected} {found:?}"
        );
    }
}

// RG-436 : chaque langage du menu a une grammaire, et se retrouve par son nom.
#[test]
fn every_language_of_the_menu_is_known() {
    for language in CodeLanguage::ALL {
        assert_eq!(CodeLanguage::find(language.written()), Some(language));
        let has_grammar = language.written().and_then(grammar).is_some();
        assert_eq!(has_grammar, language != CodeLanguage::Plain, "{language:?}");
    }
    assert_eq!(CodeLanguage::find(Some("SH")), Some(CodeLanguage::Shell));
    // RG-378
    assert_eq!(CodeLanguage::find(Some("cobol 85")), None);
    assert!(grammar("cobol 85").is_none());
}

// RG-343 : un code coupé n'importe où, puis n'importe quoi : aucun caractère perdu.
#[test]
fn no_letter_is_ever_lost() {
    let mut random = Random::new();
    let extra = [
        "/*", "*/", "\"", "'", "`", ": ", "#", "//", "12.", "$", "<", "${",
    ];
    for (cut, _) in JAVA.char_indices() {
        tokens("java", &JAVA[..cut], CodeToken::Plain);
        tokens("java", &JAVA[cut..], CodeToken::Plain);
    }
    for language in CodeLanguage::ALL {
        for _ in 0..40 {
            let mut code = String::new();
            for _ in 0..random.below(12) {
                code += random.pick(&PIECES);
                code += random.pick(&extra);
            }
            tokens(
                language.written().unwrap_or("text"),
                &code,
                CodeToken::Plain,
            );
        }
    }
}

// RG-437 : une ligne démesurée reste sans couleurs, et ne coupe pas le commentaire où elle se trouve.
#[test]
fn a_huge_line_is_left_plain() {
    let long = "1 ".repeat(LONGEST_COLORED);
    let code = format!("/*\n{long}\n1 */ 2");
    assert_eq!(tokens("java", &code, CodeToken::Number), ["2"]);
    assert_eq!(tokens("java", &code, CodeToken::Plain)[0], long);
}

// RG-634 : les lignes d'un JSON répétitif partagent quelques états, au lieu d'en avoir chacune une copie.
#[test]
fn repeated_lines_share_what_they_carry() {
    let item = ["{", "\"a\": [", "1", "],", "\"b\": 2", "},"];
    let mut states: Vec<Rc<State>> = Vec::new();
    let mut carried = Carried::default();
    for line in ["["].into_iter().chain(item.into_iter().cycle().take(600)) {
        carried = read_line(Some("json"), line, &carried, |_, _| {});
        let state = carried.0.clone().expect("a known language");
        if !states.iter().any(|known| Rc::ptr_eq(known, &state)) {
            states.push(state);
        }
    }
    assert!(states.len() <= item.len() + 1, "{}", states.len());
}
