use super::*;

// RG-553
#[test]
fn text_is_found_whatever_its_case() {
    let search = TextSearch::new("  éDIT ").expect("not empty");
    assert_eq!(search.found_in("Édit, édité, rien"), [0..4, 6..10]);
    assert!(search.is_in("un ÉDITEUR") && !search.is_in("edit"));
    assert_eq!(
        TextSearch::new("aa").expect("some").found_in("aaaaa"),
        [0..2, 2..4]
    );
    assert!(!TextSearch::new("long").expect("some").is_in("lon"));
    assert_eq!(TextSearch::new("  "), None);
}

// Les places comptent les caractères du texte d'origine.
#[test]
fn places_stay_right_after_a_special_letter() {
    let search = TextSearch::new("vite").expect("not empty");
    assert_eq!(search.found_in("İ→ Vite"), vec![3..7]);
}
