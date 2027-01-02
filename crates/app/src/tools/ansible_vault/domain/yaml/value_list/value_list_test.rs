//! Les vaults d'Ansible de `test_vaults/`, et d'autres faits ici : `linked_test.rs` vérifie que les deux
//! se valent.

use super::*;
use crate::{
    core::worker::cancelled,
    tools::ansible_vault::domain::vault::{
        encryption::encryption_test::seal, pasted_text::find_all,
    },
};

const PASSWORD: &str = "faux-mot-de-passe";
const OTHER: &str = "autre-faux";
const NAMED: &str = include_str!("../../../test_vaults/string-named.txt");

/// Une valeur YAML, indentée de `margin`. `before` va jusqu'à `!vault`.
pub fn value(before: &str, label: &str, text: &str, password: &str) -> String {
    let margin = " ".repeat(before.len() - before.trim_start().len() + 4);
    let vault = seal(text.as_bytes(), password);
    let vault = match label {
        "" => vault,
        label => vault.replacen(";1.1;AES256", &format!(";1.2;AES256;{label}"), 1),
    };
    let lines = vault.lines().map(|line| format!("{margin}{line}\n"));
    format!("{before}!vault |\n{}", lines.collect::<String>())
}

/// Trois valeurs parmi d'autres lignes, avec un bloc en commentaire.
pub fn file() -> String {
    let commented: String = value("vieux: ", "", "ancien", PASSWORD)
        .lines()
        .map(|line| format!("# {line}\n"))
        .collect();
    let deep = value("    - jeton: ", "", "deux mots", PASSWORD);
    let deep = deep.replacen("!vault |", "!vault |-  # à changer", 1);
    format!(
        "---\n# Un commentaire\nhote: \"faux.exemple\"   # en clair\n{}\n{commented}bases:\n  liste:\n{deep}{}fin: 1\n",
        value("mot: ", "", "valeur-fausse", PASSWORD),
        value("    - ", "", "", PASSWORD),
    )
}

pub fn list(text: &str) -> List {
    let document = Document::new(text.to_owned(), find_all(text), &Cancel::default());
    List::new(document.expect("not cancelled").expect("YAML values"))
}

fn follow(list: &mut List, passwords: &[&str]) -> State {
    let passwords: Vec<_> = passwords.iter().map(|text| (*text).to_owned()).collect();
    let progress = Progress::default();
    let state = list.follow(&passwords, &progress, &Cancel::default());
    state.expect("not cancelled")
}

fn opened(text: &str, passwords: &[&str]) -> List {
    let mut list = list(text);
    follow(&mut list, passwords);
    list
}

fn texts(list: &List) -> Vec<Option<&str>> {
    (0..list.len()).map(|index| list.text(index)).collect()
}

// RG-204 : l'ordre, les noms et les numéros de ligne. Le bloc en commentaire est ignoré.
#[test]
fn every_value_is_found() {
    let text = file();
    let list = list(&text);
    let entries = &list.document.entries;
    let names: Vec<_> = entries.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(names, ["mot", "jeton", ""]);
    let lines: Vec<_> = text.lines().collect();
    for entry in entries {
        assert!(lines[entry.line - 1].contains("!vault |"), "{}", entry.line);
    }
    assert_eq!(entries[0].line, 4);
    assert_eq!(list.document.labels.len(), 1);
    assert_eq!(list.document.labels[0].count, 3);
}

// F-45, RG-205 : toutes en une fois, avec l'avancement. Sans rien changer, le fichier est identique.
#[test]
fn every_value_is_opened() {
    let text = file();
    let mut list = list(&text);
    assert_eq!(follow(&mut list, &[""]), State::MissingPassword);
    assert!(list.problem(0).is_none());
    let progress = Progress::default();
    assert_eq!(progress.get(), None);
    let state = list.follow(&[format!(" {PASSWORD} ")], &progress, &Cancel::default());
    assert_eq!(state, Ok(State::Opened));
    assert_eq!(progress.get(), Some((3, 3)));
    assert_eq!(
        texts(&list),
        [Some("valeur-fausse"), Some("deux mots"), Some("")]
    );
    assert!(list.write() == text);
}

// RG-205 : annulé, aucune valeur n'est rendue.
#[test]
fn a_cancelled_calculation_stops() {
    let mut list = list(&file());
    let progress = Progress::default();
    let passwords = [PASSWORD.to_owned()];
    assert_eq!(
        list.follow(&passwords, &progress, &cancelled()),
        Err(Cancelled)
    );
    assert_eq!(list.opened_count(), 0);
    let found = find_all(NAMED);
    assert!(Document::new(NAMED.to_owned(), found, &cancelled()).is_err());
}

// RG-206 : une valeur abîmée et un vault complet ont leur erreur, les autres s'ouvrent.
#[test]
fn a_damaged_value_does_not_stop_the_others() {
    let damaged = value("b: ", "", "deux", PASSWORD);
    let damaged = damaged.trim_end().rsplit_once('\n').expect("lines").0;
    let text = format!(
        "{}{damaged}\n{}{}",
        value("a: ", "", "un", PASSWORD),
        value("c: ", "", "trois", OTHER),
        seal(b"complet", PASSWORD),
    );
    let mut list = list(&text);
    assert_eq!(list.problem(1), Some(&Problem::Damaged));
    assert_eq!(follow(&mut list, &[PASSWORD]), State::Opened);
    assert_eq!(texts(&list), [Some("un"), None, None, None]);
    assert_eq!(list.problem(1), Some(&Problem::Damaged));
    assert_eq!(list.problem(2), Some(&Problem::WrongPassword));
    assert_eq!(list.problem(3), Some(&Problem::NotAValue));
    assert_eq!((list.opened_count(), list.closed_count()), (1, 3));
    assert_eq!(
        follow(&mut opened(&text, &[""]), &["faux"]),
        State::NoneOpened
    );
}

// RG-181 : sans aucune valeur YAML, il n'y a pas de liste.
#[test]
fn whole_files_are_not_a_list() {
    let text = seal(b"un", PASSWORD) + &seal(b"deux", PASSWORD);
    let document = Document::new(text.clone(), find_all(&text), &Cancel::default());
    assert!(document.expect("not cancelled").is_none());
}

// RG-183, RG-184, RG-207 : seul le bloc modifié change, et l'original revient.
#[test]
fn only_the_changed_block_is_replaced() {
    let text = file();
    let mut list = opened(&text, &[PASSWORD]);
    list.set_text(1, "autre\nvaleur");
    assert_eq!(follow(&mut list, &[PASSWORD]), State::Encrypted);
    let changed = list.write();
    let start = text.find("    - jeton").expect("the block");
    let end = text.find("    - !vault").expect("the next block");
    assert!(changed.starts_with(&text[..start]));
    assert!(changed.ends_with(&text[end..]));
    assert!(
        changed.contains("    - jeton: !vault |  # à changer\n        $ANSIBLE_VAULT;1.1;AES256\n")
    );
    let other = opened(&changed, &[PASSWORD]);
    let expected = [Some("valeur-fausse"), Some("autre\nvaleur"), Some("")];
    assert_eq!(texts(&other), expected);

    // Une autre modification ne chiffre pas de nouveau la première.
    list.set_text(0, "x");
    follow(&mut list, &[PASSWORD]);
    let block = &changed[start..changed.find("    - !vault").expect("the next block")];
    assert!(list.write().contains(block));
    list.set_text(0, "valeur-fausse");
    list.set_text(1, "deux mots");
    assert_eq!(follow(&mut list, &[PASSWORD]), State::Opened);
    assert!(list.write() == text);
}

// RG-207 : avec des fins de ligne Windows et un nom entre guillemets.
#[test]
fn the_surroundings_are_kept() {
    let text = format!("{}{}", value("\"a b\": ", "", "un", PASSWORD), NAMED);
    let text = text.replace('\n', "\r\n");
    let mut list = opened(&text, &[PASSWORD]);
    list.set_text(0, "x");
    follow(&mut list, &[PASSWORD]);
    let changed = list.write();
    assert!(changed.starts_with("\"a b\": !vault |\r\n    $ANSIBLE_VAULT;1.1;AES256\r\n"));
    assert!(!changed.replace("\r\n", "").contains('\n'));
    assert!(changed.ends_with(&NAMED.replace('\n', "\r\n")));
}

// RG-190 : un vault tapé dans une valeur n'est pas chiffré.
#[test]
fn a_vault_in_a_value_is_not_encrypted_again() {
    let mut list = opened(&file(), &[PASSWORD]);
    list.set_text(0, NAMED);
    assert_eq!(follow(&mut list, &[PASSWORD]), State::AlreadyAVault);
    assert!(list.holds_a_vault(0) && !list.holds_a_vault(1));
}

// RG-208, RG-227 : le YAML en clair. Ce qui n'est pas déchiffré, ou pas du texte, garde son bloc.
#[test]
fn the_clear_yaml_keeps_everything_else() {
    let clear = opened(&file(), &[PASSWORD]).write_clear();
    assert!(clear.starts_with(
        "---\n# Un commentaire\nhote: \"faux.exemple\"   # en clair\nmot: valeur-fausse\n\n# vieux: !vault |\n"
    ));
    assert!(clear.ends_with(
        "bases:\n  liste:\n    - jeton: \"deux mots\"  # à changer\n    - \"\"\nfin: 1\n"
    ));

    let closed = value("b: ", "", "deux", OTHER);
    let binary = include_str!("../../../test_vaults/binary.txt").replace('\n', "\n  ");
    let binary = format!("c: !vault |\n  {}\n", binary.trim_end());
    let text = format!("{}{closed}{binary}", value("a: ", "", "un", PASSWORD));
    let list = opened(&text, &[PASSWORD]);
    assert_eq!(list.write_clear(), format!("a: un\n{closed}{binary}"));
    assert_eq!((list.opened_count(), list.closed_count()), (2, 2));
    assert_eq!(list.binary_size(2), Some(5));
}

/// Deux étiquettes, chacune avec son mot de passe. La dernière valeur « dev » a celui de « prod ».
fn labelled() -> String {
    [
        value("a: ", "dev", "un", PASSWORD),
        value("b: ", "prod", "deux", OTHER),
        value("c: ", "dev", "trois", OTHER),
    ]
    .concat()
}

// RG-730, RG-731 : le mot de passe de l'étiquette, et aucun autre.
#[test]
fn each_label_has_its_password() {
    let text = labelled();
    let wrong = Some(&Problem::WrongPassword);
    let list = opened(&text, &[PASSWORD, OTHER]);
    let labels = list.document.labels.iter().map(|label| &*label.name);
    assert_eq!(labels.collect::<Vec<_>>(), ["dev", "prod"]);
    assert_eq!(texts(&list), [Some("un"), Some("deux"), None]);
    assert_eq!(list.problem(2), wrong);
    // Inversés, « prod » reste fermé.
    let list = opened(&text, &[OTHER, PASSWORD]);
    assert_eq!(texts(&list), [None, None, Some("trois")]);
    // Un champ vide manque, il n'est pas incorrect.
    let mut list = opened(&text, &[PASSWORD, ""]);
    assert_eq!(texts(&list), [Some("un"), None, None]);
    assert!(list.problem(1).is_none() && list.problem(2) == wrong);
    // Faux, puis vidé, puis bon.
    follow(&mut list, &[PASSWORD, "faux"]);
    assert_eq!(list.problem(1), wrong);
    follow(&mut list, &[PASSWORD, ""]);
    assert!(list.problem(1).is_none());
    follow(&mut list, &[PASSWORD, OTHER]);
    assert_eq!(list.text(1), Some("deux"));
}

// RG-730 : le même vault sous trois étiquettes ne s'ouvre qu'avec le bon champ.
#[test]
fn a_password_never_opens_another_label() {
    let one = value("mot: ", "dev", "un", PASSWORD);
    let text = ["dev", "prod", ""].map(|label| match label {
        "" => one.replace(";dev", ""),
        label => one.replace(";dev", &format!(";{label}")),
    });
    let text = text.concat();
    for good in 0..3 {
        let passwords = [0, 1, 2].map(|field| if field == good { PASSWORD } else { OTHER });
        let list = opened(&text, &passwords);
        assert_eq!(list.opened_count(), 1);
        for index in 0..3 {
            let problem = (index != good).then_some(&Problem::WrongPassword);
            assert_eq!(list.problem(index), problem, "{good} {index}");
        }
    }
}

// Deux valeurs du même nom gardent chacune leur contenu, sous une étiquette ou deux.
#[test]
fn two_values_of_the_same_name_stay_apart() {
    for (second, passwords) in [("dev", &[PASSWORD][..]), ("prod", &[PASSWORD, OTHER])] {
        let password = passwords.last().expect("a password");
        let text =
            value("mot: ", "dev", "un", PASSWORD) + &value("mot: ", second, "deux", password);
        let mut list = opened(&text, passwords);
        assert_eq!(texts(&list), [Some("un"), Some("deux")]);
        assert_eq!(list.write_clear(), "mot: un\nmot: deux\n");
        list.set_text(1, "x");
        follow(&mut list, passwords);
        assert_eq!(
            texts(&opened(&list.write(), passwords)),
            [Some("un"), Some("x")]
        );
    }
}

// RG-214 : un deuxième mot de passe ouvre ce qui manque, sans rien modifier.
#[test]
fn a_second_password_never_changes_the_file() {
    let text = value("a: ", "", "un", PASSWORD) + &value("b: ", "", "deux", OTHER);
    let mut list = opened(&text, &[PASSWORD]);
    assert_eq!(follow(&mut list, &["faux"]), State::Opened);
    assert!(list.ignores(0, "faux") && !list.ignores(0, PASSWORD) && !list.ignores(0, ""));
    assert!(list.write() == text);
    // Une valeur modifiée garde le mot de passe qui l'a ouverte.
    list.set_text(0, "x");
    follow(&mut list, &["faux"]);
    assert_eq!(
        texts(&opened(&list.write(), &[PASSWORD])),
        [Some("x"), None]
    );
    list.set_text(0, "un");

    // La dernière valeur s'ouvre : rien n'est encore chiffré de nouveau, même au calcul suivant.
    for _ in 0..2 {
        assert_eq!(follow(&mut list, &[OTHER]), State::Opened);
        assert_eq!(list.opened_count(), 2);
        assert!(list.write() == text && !list.ignores(0, OTHER));
    }
    // Tout est ouvert : cette fois, le mot de passe change partout.
    assert_eq!(follow(&mut list, &["nouveau"]), State::NewPassword);
    let changed = list.write();
    assert_eq!(
        texts(&opened(&changed, &["nouveau"])),
        [Some("un"), Some("deux")]
    );
    // RG-184, RG-186
    assert_eq!(follow(&mut list, &[" "]), State::MissingPassword);
    assert!(list.lacks_a_password(&[String::new()]));
    assert_eq!(follow(&mut list, &[OTHER]), State::Opened);
    assert!(list.write() == text);
}

// RG-730 : changer le mot de passe d'une étiquette ne change pas les valeurs d'une autre.
#[test]
fn a_new_password_only_changes_its_label() {
    let text = value("a: ", "dev", "un", OTHER) + &value("b: ", "prod", "deux", OTHER);
    let mut list = opened(&text, &["", OTHER]);
    assert_eq!(list.opened_count(), 1);
    // Un mauvais mot de passe pour « dev » ne modifie rien.
    assert_eq!(follow(&mut list, &["autre-chose", OTHER]), State::Opened);
    assert!(list.write() == text);
    assert_eq!(follow(&mut list, &[OTHER, OTHER]), State::Opened);
    assert_eq!(follow(&mut list, &[OTHER, "nouveau"]), State::NewPassword);
    let changed = opened(&list.write(), &[OTHER, "nouveau"]);
    assert_eq!(texts(&changed), [Some("un"), Some("deux")]);
    // RG-193 : les étiquettes restent.
    assert_eq!(changed.document.labels.len(), 2);
}

// RG-214, à la lettre : une valeur abîmée empêche de changer le mot de passe de son étiquette.
#[test]
fn a_damaged_value_blocks_a_new_password() {
    let damaged = value("b: ", "", "deux", PASSWORD).replacen("    3", "    ", 1);
    let text = value("a: ", "", "un", PASSWORD) + &damaged;
    let mut list = opened(&text, &[PASSWORD]);
    assert_eq!(list.problem(1), Some(&Problem::Damaged));
    assert_eq!(follow(&mut list, &["nouveau"]), State::Opened);
    assert!(list.write() == text && list.ignores(0, "nouveau"));
}

// RG-199 : prévenu pour une valeur ou un mot de passe modifié, jusqu'à la copie.
#[test]
fn an_uncopied_change_is_noticed() {
    let warns = |list: &List, password: &str| list.has_uncopied_change(&[password.to_owned()]);
    let mut list = opened(&file(), &[PASSWORD]);
    assert!(!warns(&list, PASSWORD));
    // Pas encore calculé, déjà à perdre.
    assert!(warns(&list, "nouveau"));
    list.set_text(0, "x");
    assert!(warns(&list, PASSWORD));
    follow(&mut list, &[PASSWORD]);
    list.mark_as_copied();
    assert!(!warns(&list, PASSWORD));
    list.set_text(0, "valeur-fausse");
    assert!(warns(&list, PASSWORD));
    follow(&mut list, &[PASSWORD]);
    list.mark_as_copied();
    assert!(!warns(&list, PASSWORD));
}

// RG-182 : les lignes des blocs que Ansible ne lit pas. Modifié, un bloc est écrit avec `|`.
#[test]
fn folded_blocks_are_listed() {
    let folded = value("b: ", "", "deux", PASSWORD).replace('|', ">");
    let text = value("a: ", "", "un", PASSWORD) + &folded;
    let mut list = opened(&text, &[PASSWORD]);
    let line = list.document.entries[1].line;
    assert_eq!(list.folded_lines(), [line]);
    list.set_text(1, "x");
    follow(&mut list, &[PASSWORD]);
    assert!(list.folded_lines().is_empty() && !list.write().contains('>'));
}

// Un mot de passe saisi avant le fichier va dans le champ de l'étiquette qu'il ouvre.
#[test]
fn a_password_finds_its_label() {
    let list = list(&labelled());
    for (password, field) in [(PASSWORD, 0), (OTHER, 1), ("faux", 0), ("", 0)] {
        assert_eq!(list.field_for(password, &Cancel::default()), Ok(field));
    }
}
