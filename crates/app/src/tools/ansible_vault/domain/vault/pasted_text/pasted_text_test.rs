use super::*;

const HEADER: &str = "$ANSIBLE_VAULT;1.1;AES256";

fn digits(text: &str) -> Result<String, Problem> {
    find(text).map(|pasted| pasted.digits)
}

fn block(text: &str) -> Block {
    find(text).expect("a vault").block.expect("a YAML value")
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
        let found = found.expect("a vault");
        assert_eq!(found.digits, "12ab34", "{text}");
        assert!(!found.block.is_some_and(|block| block.is_folded), "{text}");
        // RG-223 : seulement le vault, sans le retour à la ligne qui le suit.
        let place = &text[found.place];
        let before = before.lines().last().unwrap_or_default();
        assert!(place.starts_with(before) && place.ends_with("34"), "{text}");
        assert_eq!(&text[found.header], HEADER, "{text}");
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
        assert!(block(&text).is_folded, "{before}");
    }
    let quoted = format!("db: !vault | # pas >\n  {HEADER}\n  12\n");
    assert!(!block(&quoted).is_folded);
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

// F-41, RG-192, RG-224 : ce qui est à garder autour du vault.
#[test]
fn the_name_and_its_surroundings_are_read() {
    for (line, before, name) in [
        ("db_password: !vault |", "db_password: ", "db_password"),
        ("  db:   !vault |-", "  db:   ", "db"),
        ("- !vault |", "- ", ""),
        ("  - db: !vault |", "  - db: ", "db"),
        ("- - db: !vault-encrypted |", "- - db: ", "db"),
        ("!vault |", "", ""),
        (
            "\"mot de passe\": !vault |",
            "\"mot de passe\": ",
            "\"mot de passe\"",
        ),
    ] {
        let found = block(&format!("{line}\n\n    {HEADER}\n    12\n"));
        assert_eq!((&*found.before, &*found.name), (before, name), "{line}");
        assert_eq!(found.indentation, "    ", "{line}");
        assert_eq!(found.comment, "", "{line}");
    }
    let commented = block(&format!(
        "db: !vault |-  # faux # x \r\n  {HEADER}\r\n  12\r\n"
    ));
    assert_eq!(commented.comment, "# faux # x");
    assert_eq!(commented.line_end, "\r\n");
    // Un texte qui parle de vaults n'est pas une valeur YAML.
    let file = find(&format!("# un !vault complet\n{HEADER}\n12\n")).expect("a vault");
    assert_eq!(file.block, None);
}

// F-42
#[test]
fn the_label_is_read() {
    let label = |header: &str| find(&format!("{header}\n12\n")).expect("a vault").label;
    assert_eq!(label(HEADER), "");
    assert_eq!(label("$ANSIBLE_VAULT;1.2;AES256;dev"), "dev");
    assert_eq!(label("$ANSIBLE_VAULT;1.2;AES256; un deux "), "un deux");
}

// RG-190 : un YAML qui contient aussi autre chose peut être chiffré en entier, comme avec Ansible.
#[test]
fn a_vault_alone_is_recognized() {
    let vault = format!("{HEADER}\n12\n");
    for text in [
        vault.clone(),
        format!("\n  {vault}\n"),
        format!("db: !vault |\n  {HEADER}\n  12\n"),
        "$ANSIBLE_VAULT;1.1".to_owned(),
    ] {
        assert!(is_only_a_vault(&text), "{text}");
    }
    for text in [
        String::new(),
        "faux-secret".to_owned(),
        format!("un: 1\ndb: !vault |\n  {HEADER}\n  12\n"),
        format!("db: !vault |\n  {HEADER}\n  12\ndeux: 2\n"),
    ] {
        assert!(!is_only_a_vault(&text), "{text}");
    }
}

// RG-550 : seulement une étiquette, et seulement en 1.1. Un vault mis en commentaire ne compte pas.
#[test]
fn a_label_is_ignored_in_the_old_version() {
    for (header, expected) in [
        ("$ANSIBLE_VAULT;1.1;AES256;dev", true),
        (
            "a: 1\nb: !vault |\n    $ANSIBLE_VAULT;1.1;AES256;dev\r\n    12",
            true,
        ),
        ("$ANSIBLE_VAULT;1.1;AES256", false),
        ("$ANSIBLE_VAULT;1.1;AES256; ", false),
        ("$ANSIBLE_VAULT;1.2;AES256;dev", false),
        ("# $ANSIBLE_VAULT;1.1;AES256;dev", false),
        ("", false),
    ] {
        assert_eq!(has_ignored_label(header), expected, "{header:?}");
    }
}
