//! Les vaults de `test_vaults/` sont produits par le vrai `ansible-vault`, `ansible-core` 2.21.7, avec
//! de fausses données.

use super::{super::encryption::encryption_test::seal, *};

const PASSWORD: &str = "faux-mot-de-passe";
const FILE: &str = include_str!("../test_vaults/file-1.1.txt");
const FILE_TEXT: &str = "utilisateur: test\nmot: valeur-fausse\n";
const LABELLED: &str = include_str!("../test_vaults/file-1.2.txt");
const ACCENTS: &str = include_str!("../test_vaults/accents.txt");
const EMPTY: &str = include_str!("../test_vaults/empty.txt");
const CRLF: &str = include_str!("../test_vaults/crlf.txt");
const BINARY: &str = include_str!("../test_vaults/binary.txt");
const NAMED: &str = include_str!("../test_vaults/string-named.txt");
const UNNAMED: &str = include_str!("../test_vaults/string-1.2.txt");

fn report(encrypted: &str, password: &str) -> Report {
    let request = Request {
        encrypted: encrypted.to_owned(),
        password: password.to_owned(),
    };
    run(request, &Cancel::default()).expect("not cancelled")
}

fn read(encrypted: &str) -> Reading {
    report(encrypted, PASSWORD).reading
}

fn text(expected: &str) -> Reading {
    Reading::Text(expected.to_owned())
}

// F-38, RG-178, RG-187 : ce qu'Ansible a chiffré est lu exactement.
#[test]
fn vaults_from_ansible_are_read() {
    assert_eq!(read(FILE), text(FILE_TEXT));
    assert_eq!(read(LABELLED), text("valeur-fausse"));
    assert_eq!(read(EMPTY), text(""));
    assert_eq!(read(CRLF), text("un\r\ndeux\r\n"));
    let accents = report(ACCENTS, "faux mot de passe é").reading;
    assert_eq!(accents, text("été, œuf, 日本\n"));
}

// RG-175 : tel quel, indenté, avec des lignes vides, des fins de ligne Windows et en majuscules.
#[test]
fn a_vault_is_recognized_in_any_shape() {
    let indented: String = FILE.lines().map(|line| format!("\t  {line}\n")).collect();
    for shape in [
        format!("\n\n  \n{FILE}\n \n"),
        indented.clone(),
        FILE.replace('\n', "\r\n"),
        FILE.replace('\n', "\n\n"),
        FILE.to_uppercase(),
        format!("\r\n{}", indented.to_uppercase().replace('\n', " \r\n")),
        FILE.trim_end().to_owned(),
    ] {
        assert_eq!(read(&shape), text(FILE_TEXT), "{shape}");
    }
}

// F-41, RG-180 : un bloc YAML, avec et sans nom, dans une liste, et avec chaque écriture.
#[test]
fn a_yaml_block_is_read() {
    let vault = text("valeur-fausse");
    assert_eq!(read(NAMED), vault);
    assert_eq!(read(UNNAMED), vault);
    let start = "db_password: !vault |";
    for line in [
        "db_password: !vault |-",
        "db_password: !vault |  # faux commentaire",
        "db_password: !vault-encrypted |",
        "- !vault |",
        "- db_password: !vault |",
        "!vault |",
    ] {
        let block = NAMED.replace(start, line);
        assert_ne!(block, "", "{line}");
        assert_eq!(read(&block), vault, "{line}");
        let inside = format!("un: 1\n{}\ndeux: 2\n", block.trim_end());
        assert_eq!(read(&inside), vault, "{line}");
    }
    // RG-182 : lu quand même, et signalé.
    let folded = report(&NAMED.replace(start, "db_password: !vault >"), PASSWORD);
    assert_eq!((folded.reading, folded.is_folded), (vault, true));
}

// RG-177 : un mauvais mot de passe, puis un caractère changé, ne donnent jamais de texte.
#[test]
fn nothing_is_shown_without_the_right_digest() {
    let wrong = Reading::Failed(Problem::WrongPassword);
    assert_eq!(report(FILE, "autre").reading, wrong);
    // L'avant-dernier chiffre reste un chiffre : seul le contenu chiffré change.
    let end = FILE.trim_end();
    let (start, last) = end.split_at(end.len() - 1);
    let other = if last == "1" { "2" } else { "1" };
    assert_eq!(read(&format!("{start}{other}")), wrong);
}

// RG-177 : chaque chiffre compte. Aucun changement ne donne un texte.
#[test]
fn any_changed_digit_is_refused() {
    let start = "$ANSIBLE_VAULT;1.1;AES256\n".len();
    for at in (start..NAMED.trim_end().len().min(FILE.trim_end().len())).step_by(37) {
        let digit = &FILE[at..=at];
        if digit == "\n" {
            continue;
        }
        let other = if digit == "3" { "4" } else { "3" };
        let changed = format!("{}{other}{}", &FILE[..at], &FILE[at + 1..]);
        assert!(matches!(read(&changed), Reading::Failed(_)), "{at}");
    }
}

// RG-179 : la taille seule.
#[test]
fn a_binary_content_only_gives_its_size() {
    assert_eq!(read(BINARY), Reading::Binary(5));
}

// RG-195 : vide ou fait d'espaces, il manque. Les espaces autour ne comptent pas.
#[test]
fn the_password_is_read_like_ansible_does() {
    assert_eq!(report(FILE, "").reading, Reading::MissingPassword);
    assert_eq!(report(FILE, " \n").reading, Reading::MissingPassword);
    let spaced = format!("  {PASSWORD}\n");
    assert_eq!(report(FILE, &spaced).reading, text(FILE_TEXT));
}

// Un vault abîmé est signalé même sans mot de passe.
#[test]
fn a_problem_does_not_wait_for_the_password() {
    let cut = &FILE[..FILE.len() / 2];
    assert_eq!(report(cut, "").reading, Reading::Failed(Problem::Damaged));
    let other = report("bonjour", "").reading;
    assert_eq!(other, Reading::Failed(Problem::NotAVault));
    assert_eq!(report(" \n", PASSWORD), Report::default());
}

#[test]
fn a_big_vault_is_read() {
    let content = "ligne\n".repeat(200_000);
    assert_eq!(read(&seal(content.as_bytes(), PASSWORD)), text(&content));
}
