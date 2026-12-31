use super::*;

// RG-541 : la première ligne et les chiffres d'un vault, avec ou sans retrait. Un nombre du YAML n'en est
// pas un.
#[test]
fn only_the_lines_of_a_vault_have_their_own_colors() {
    for visuals in [Visuals::dark(), Visuals::light()] {
        let header = Some(theme::tool_color(&visuals, themes::HEADER));
        let digits = Some(visuals.weak_text_color());
        let mut above = None;
        for (line, expected) in [
            ("port: !vault |", None),
            ("          $ANSIBLE_VAULT;1.2;AES256;dev", header),
            ("          6162636465", digits),
            ("          61\r", digits),
            ("12", digits),
            ("nom: 12", None),
            ("12", None),
            ("$ANSIBLE_VAULT;1.1;AES256", header),
            ("61", digits),
            ("", None),
            ("61", None),
        ] {
            above = vault_line(&visuals, line, above);
            assert_eq!(above, expected, "{line:?}");
        }
    }
}
