use super::*;

fn generated(token: &str) -> Draft {
    Draft {
        token: token.to_owned(),
        original: None,
        edits: Some(Edits::default()),
    }
}

// RG-122, RG-123 : sans sa clé, un token généré et signé garde sa signature.
#[test]
fn a_generated_token_survives_without_its_secret() {
    let mut draft = generated("a.b.c");
    draft.survive_without_secret();
    let edits = draft.edits.expect("still edited");
    assert_eq!(edits.base, "a.b.c");
    assert!(edits.is_base_signed_here);

    // RG-111 : pas encore signé, il reste « À signer ».
    for token in ["a.b.", ""] {
        let mut draft = generated(token);
        draft.survive_without_secret();
        assert!(draft == generated(token));
    }
}

// RG-121 : une page est vide sans token ni JSON, espaces compris.
#[test]
fn a_draft_with_only_spaces_is_blank() {
    assert!(generated(" \n").is_blank());
    assert!(!generated("a").is_blank());
    let mut draft = generated("");
    draft.edits.as_mut().expect("edits").content = "{".to_owned();
    assert!(!draft.is_blank());
    assert_eq!(draft.size(), 1);
}

// RG-131 : un champ absent d'un ancien fichier, ou inconnu, ne le rend pas illisible.
#[test]
fn a_partial_file_is_accepted() {
    let page: Page = serde_json::from_str(r#"{"name":"A","future":1}"#).expect("valid page");
    assert!(page == Page::new("A".to_owned()));
    // RG-123 : une clé absente ne laisse pas de trace dans le fichier.
    let text = serde_json::to_string(&page).expect("valid page");
    assert!(!text.contains("secret"), "{text}");
}
