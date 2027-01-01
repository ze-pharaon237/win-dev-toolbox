use super::{super::pasted_text::find, *};

const LABELLED: &str = include_str!("../../../test_vaults/file-1.2.txt");
const FILE: &str = include_str!("../../../test_vaults/file-1.1.txt");
const NAMED: &str = include_str!("../../../test_vaults/string-named.txt");
const UNNAMED: &str = include_str!("../../../test_vaults/string-1.2.txt");

fn original(text: &str) -> Original {
    Original::new(text.to_owned(), find(text).expect("a vault"))
}

fn shape(form: Form, name: &str, label: &str) -> Shape {
    Shape {
        form,
        name: name.to_owned(),
        label: label.to_owned(),
    }
}

// F-39, F-41, RG-192 : un nouveau vault s'écrit exactement comme avec Ansible.
#[test]
fn a_new_vault_is_written_like_ansible_does() {
    for (vault, shape) in [
        (FILE, shape(Form::File, "", "")),
        (LABELLED, shape(Form::File, "sans effet", " dev ")),
        (NAMED, shape(Form::YamlValue, "db_password", "")),
        (UNNAMED, shape(Form::YamlValue, "", "dev")),
    ] {
        let digits = original(vault).pasted.digits;
        assert_eq!(shape.write(&digits, None), vault);
    }
}

// RG-184, RG-191 : la forme suit le vault collé, et sans changement le texte est identique.
#[test]
fn an_unchanged_vault_keeps_its_text() {
    let named = NAMED.replace("|", "|-  # faux");
    let odd = format!("\n  {}", FILE.to_uppercase().replace('\n', "\r\n  "));
    for (text, form, name, label) in [
        (FILE, Form::File, "", ""),
        (LABELLED, Form::File, "", "dev"),
        (UNNAMED, Form::YamlValue, "", "dev"),
        (&named, Form::YamlValue, "db_password", ""),
        (&odd, Form::File, "", ""),
    ] {
        let original = original(text);
        assert_eq!(original.shape, shape(form, name, label));
        let digits = &original.pasted.digits;
        assert_eq!(original.shape.write(digits, Some(&original)), text);
    }
}

// RG-193 : seule la première ligne du vault change, et la version suit l'étiquette.
#[test]
fn a_label_only_changes_the_first_line() {
    let around = format!("un: 1\n{}deux: 2\n", NAMED.replace("|", "|-  # faux"));
    for text in [NAMED, &around, &FILE.to_uppercase()] {
        let original = original(text);
        let mut labelled = original.shape.clone();
        labelled.label = "prod".to_owned();
        let written = labelled.write(&original.pasted.digits, Some(&original));
        let expected = text.replace(";1.1;AES256", ";1.2;AES256;prod");
        assert_eq!(written, expected);
    }
    let original = original(LABELLED);
    let without = shape(Form::File, "", "").write(&original.pasted.digits, Some(&original));
    assert_eq!(without, LABELLED.replace(";1.2;AES256;dev", ";1.1;AES256"));
}

// RG-192, RG-223 : d'autres chiffres ne changent que le bloc, écrit avec `!vault |`.
#[test]
fn new_digits_only_change_the_block() {
    let header = "$ANSIBLE_VAULT;1.1;AES256";
    for (line, expected) in [
        ("- db: !vault |-", "- db: !vault |"),
        ("db: !vault-encrypted |", "db: !vault |"),
        ("db: !vault >  # faux", "db: !vault |  # faux"),
        ("\"a b\": !vault |", "\"a b\": !vault |"),
    ] {
        let text = |line: &str, digits: &str| {
            format!("# été\nun: 1\n\n{line}\n    {header}\n    {digits}\n\ndeux: 2 # faux\n")
        };
        let original = original(&text(line, "12ab"));
        let written = original.shape.write("34", Some(&original));
        assert_eq!(written, text(expected, "34"));
        assert!(original.shape.is_allowed(Some(&original)), "{line}");
        assert!(!original.shape.keeps_writing("34", &original));
    }
    let windows = original(&format!("db: !vault |\r\n  {header}\r\n  12\r\nun: 1\r\n"));
    assert_eq!(
        windows.shape.write("34", Some(&windows)),
        format!("db: !vault |\r\n  {header}\r\n  34\r\nun: 1\r\n")
    );
}

// RG-192 : le nom change, s'ajoute ou disparaît. Le YAML reste valable.
#[test]
fn the_name_can_change() {
    let header = "$ANSIBLE_VAULT;1.1;AES256";
    for (before, name, after, indentation) in [
        ("db: !vault |", "autre", "autre: !vault |", "  "),
        ("  - db: !vault |", "autre", "  - autre: !vault |", "      "),
        ("  - db: !vault |", "", "  - !vault |", "      "),
        ("- !vault |", "autre", "- autre: !vault |", "    "),
    ] {
        let spaces = if before == "- !vault |" {
            "  "
        } else {
            indentation
        };
        let original = original(&format!("{before}\n{spaces}{header}\n{spaces}12\n"));
        let written = shape(Form::YamlValue, name, "").write("12", Some(&original));
        let expected = format!("{after}\n{indentation}{header}\n{indentation}12\n");
        assert_eq!(written, expected);
    }
}

// RG-191 : passer d'une forme à l'autre garde les chiffres, et revenir ramène l'original.
#[test]
fn the_form_only_changes_the_presentation() {
    let text = format!("un: 1\n{NAMED}deux: 2\n");
    let original = original(&text);
    let digits = &original.pasted.digits;
    let file = shape(Form::File, "db_password", "").write(digits, Some(&original));
    // Seulement le vault : Ansible refuse un fichier qui contient autre chose.
    assert!(file.starts_with("$ANSIBLE_VAULT;1.1;AES256\n") && !file.contains("deux"));
    assert_eq!(&find(&file).expect("a vault").digits, digits);
    assert!(file.lines().all(|line| line.len() <= 80));
    assert_eq!(original.shape.write(digits, Some(&original)), text);

    let file = self::original(FILE);
    let value = shape(Form::YamlValue, "db", "").write(&file.pasted.digits, Some(&file));
    let start = "db: !vault |\n          $ANSIBLE_VAULT;1.1;AES256\n          6131";
    assert!(value.starts_with(start), "{value}");
}

// RG-192, RG-194, RG-224
#[test]
fn some_names_and_labels_are_refused() {
    let name = |name: &str| shape(Form::YamlValue, name, "");
    for allowed in ["", "db_password", "db-1.x"] {
        assert!(name(allowed).is_allowed(None), "{allowed}");
    }
    for refused in ["a b", "é", "a:", "\"a\"", " a"] {
        assert!(!name(refused).is_allowed(None), "{refused}");
    }
    assert!(shape(Form::File, "a b", "").is_allowed(None));
    let pasted = original(&NAMED.replace("db_password", "\"a b\""));
    assert!(name("\"a b\"").is_allowed(Some(&pasted)));
    assert!(!name("\"a c\"").is_allowed(Some(&pasted)));

    let label = |label: &str| shape(Form::File, "", label).is_allowed(None);
    assert!(label("") && label("dev") && label("un deux!"));
    for refused in ["a;b", "é", "a\tb"] {
        assert!(!label(refused), "{refused}");
    }
}
