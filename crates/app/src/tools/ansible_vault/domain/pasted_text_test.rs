use super::*;

const HEADER: &str = "$ANSIBLE_VAULT;1.1;AES256";

fn digits(text: &str) -> Result<String, Problem> {
    find(text).map(|pasted| pasted.digits)
}

// RG-180 : seul le bloc compte, quel que soit ce qui l'entoure.
#[test]
fn a_block_stops_where_the_yaml_goes_on() {
    for (before, after) in [
        ("", ""),
        ("db: !vault |\n", "other: 1\n"),
        (
            "db: !vault |-  # faux commentaire\n",
            "# faux commentaire\n",
        ),
        ("db: !vault-encrypted |\n", "...\n"),
        ("- !vault |\n", "- 12\n"),
        ("a:\n  - db: !vault |\n", "    c: ab\n"),
        ("db: !vault |\n", "ab: 12\n"),
        ("db: !vault |\n", "faux\n"),
    ] {
        let text = format!("{before}      {HEADER}\n      12ab\n      34\n\n{after}");
        let found = find(&text);
        let expected = Pasted {
            digits: "12ab34".to_owned(),
            is_folded: false,
        };
        assert_eq!(found, Ok(expected), "{text}");
    }
}

// RG-182
#[test]
fn a_folded_block_is_noticed() {
    for before in [
        "db: !vault >",
        "!vault >-",
        "- db: !vault-encrypted   > # x",
    ] {
        let text = format!("{before}\n\n  {HEADER}\n  12\n");
        assert!(find(&text).expect("a vault").is_folded, "{before}");
    }
    let quoted = format!("db: !vault | # pas >\n  {HEADER}\n  12\n");
    assert!(!find(&quoted).expect("a vault").is_folded);
}

// RG-181 : un vault mis en commentaire ne compte pas.
#[test]
fn several_vaults_are_counted() {
    let two = format!("{HEADER}\n12\n{HEADER}\n34\n");
    assert_eq!(digits(&two), Err(Problem::Several(2)));
    let commented = format!("#  {HEADER}\n#  12\n{HEADER}\n34\n");
    assert_eq!(digits(&commented), Ok("34".to_owned()));
}

// RG-178 : ce qui n'est pas pris en charge est nommé, un texte quelconque ne l'est jamais (RG-15).
#[test]
fn the_first_line_is_checked() {
    let header = |header: &str| digits(&format!("{header}\n12\n"));
    let version = |name: &str| Err(Problem::UnsupportedVersion(name.to_owned()));
    let cipher = |name: &str| Err(Problem::UnsupportedCipher(name.to_owned()));
    assert_eq!(header("$ANSIBLE_VAULT;1.0;AES"), version("1.0"));
    assert_eq!(header("$ANSIBLE_VAULT;1.3;AES256"), version("1.3"));
    assert_eq!(header("$ANSIBLE_VAULT;1.1;AES"), cipher("AES"));
    assert_eq!(header("$ANSIBLE_VAULT;1.2;AES256;dev"), Ok("12".to_owned()));
    for damaged in [
        "$ANSIBLE_VAULT",
        "$ANSIBLE_VAULT;1.1",
        "$ANSIBLE_VAULT;faux secret;AES256",
        "$ANSIBLE_VAULT;un-texte-beaucoup-trop-long;AES256",
    ] {
        assert_eq!(header(damaged), Err(Problem::Damaged), "{damaged}");
    }
    assert_eq!(digits("bonjour"), Err(Problem::NotAVault));
}

#[test]
fn an_unexpected_character_is_a_damaged_vault() {
    let text = format!("{HEADER}\n12ab\n12zb\n");
    assert_eq!(digits(&text), Err(Problem::Damaged));
}
