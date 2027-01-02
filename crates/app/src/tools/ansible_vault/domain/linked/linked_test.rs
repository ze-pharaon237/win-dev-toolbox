//! Les vaults de `test_vaults/` sont produits par le vrai `ansible-vault`, `ansible-core` 2.21.7, avec
//! de fausses données.

use super::*;
use crate::{
    core::worker::cancelled,
    tools::ansible_vault::domain::vault::{encryption::encryption_test::seal, shape::Form},
};

const PASSWORD: &str = "faux-mot-de-passe";
const FILE: &str = include_str!("../../test_vaults/file-1.1.txt");
const FILE_TEXT: &str = "utilisateur: test\nmot: valeur-fausse\n";
const LABELLED: &str = include_str!("../../test_vaults/file-1.2.txt");
const ACCENTS: &str = include_str!("../../test_vaults/accents.txt");
const EMPTY: &str = include_str!("../../test_vaults/empty.txt");
const CRLF: &str = include_str!("../../test_vaults/crlf.txt");
const BINARY: &str = include_str!("../../test_vaults/binary.txt");
const NAMED: &str = include_str!("../../test_vaults/string-named.txt");
const UNNAMED: &str = include_str!("../../test_vaults/string-1.2.txt");

/// Ce que l'interface garde d'un calcul à l'autre.
#[derive(Default)]
struct Page {
    known: Known,
    state: State,
    encrypted: String,
    clear: ClearText,
    password: String,
    shape: Shape,
}

impl Page {
    fn paste(encrypted: &str, password: &str) -> Self {
        let mut page = Self {
            encrypted: encrypted.to_owned(),
            password: password.to_owned(),
            ..Self::default()
        };
        let request = Request::Read {
            encrypted: encrypted.to_owned(),
            passwords: Passwords {
                single: password.to_owned(),
                single_label: String::new(),
                by_label: Vec::new(),
            },
            progress: Arc::default(),
        };
        page.apply(run(request, &Cancel::default()).expect("not cancelled"));
        page
    }

    fn apply(&mut self, report: Report) {
        self.known = report.known;
        self.state = report.state;
        self.encrypted = report
            .encrypted
            .unwrap_or(std::mem::take(&mut self.encrypted));
        self.clear = report.clear.unwrap_or(std::mem::take(&mut self.clear));
        self.shape = report.shape.unwrap_or(std::mem::take(&mut self.shape));
    }

    fn is_text(&self) -> bool {
        let content = self.known.opened.as_ref().map(|secret| &secret.content);
        !self.known.is_closed() && !matches!(content, Some(Content::Binary(_)))
    }

    fn follow(&mut self) {
        let request = Request::Follow {
            known: self.known.clone(),
            clear: self.is_text().then(|| self.clear.clone()),
            password: self.password.clone(),
            shape: self.shape.clone(),
        };
        self.apply(run(request, &Cancel::default()).expect("not cancelled"));
    }

    fn write(&mut self, text: &str) {
        text.clone_into(&mut self.clear.text);
        self.follow();
    }

    fn change_password(&mut self, password: &str) {
        password.clone_into(&mut self.password);
        self.follow();
    }

    /// Ce que lit quelqu'un qui reçoit le vault affiché.
    fn read_back(&self, password: &str) -> String {
        let other = Self::paste(&self.encrypted, password);
        assert_eq!(other.state, State::Opened, "{}", self.encrypted);
        other.clear.into_content()
    }
}

/// Le contenu d'un vault, ou pourquoi il n'est pas lu.
fn open_with(encrypted: &str, password: &str) -> Result<Content, State> {
    let page = Page::paste(encrypted, password);
    let Some(secret) = page.known.opened else {
        assert_eq!(page.clear, ClearText::default());
        return Err(page.state);
    };
    assert_eq!((page.state, &*page.encrypted), (State::Opened, encrypted));
    drop(page.known.original);
    Ok(Arc::into_inner(secret).expect("only one owner").content)
}

fn read(encrypted: &str) -> Result<Content, State> {
    open_with(encrypted, PASSWORD)
}

fn text(expected: &str) -> Result<Content, State> {
    Ok(Content::Text(expected.to_owned()))
}

// F-38, RG-178, RG-187 : ce qu'Ansible a chiffré est lu exactement.
#[test]
fn vaults_from_ansible_are_read() {
    assert_eq!(read(FILE), text(FILE_TEXT));
    assert_eq!(read(LABELLED), text("valeur-fausse"));
    assert_eq!(read(EMPTY), text(""));
    assert_eq!(read(CRLF), text("un\r\ndeux\r\n"));
    let accents = open_with(ACCENTS, "faux mot de passe é");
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
    let folded = NAMED.replace(start, "db_password: !vault >");
    assert_eq!(read(&folded), vault);
    let mut page = Page::paste(&folded, PASSWORD);
    assert!(page.known.is_folded);
    // Une valeur modifiée est écrite avec « | » : il n'y a plus rien à signaler.
    page.write("autre");
    assert!(!page.known.is_folded && page.encrypted.starts_with(start));
}

// RG-177 : un mauvais mot de passe, puis un caractère changé, ne donnent jamais de texte.
#[test]
fn nothing_is_shown_without_the_right_digest() {
    let wrong = Err(State::Failed(Problem::WrongPassword));
    assert_eq!(open_with(FILE, "autre"), wrong);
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
        assert!(matches!(read(&changed), Err(State::Failed(_))), "{at}");
    }
}

// RG-179 : la taille seule.
#[test]
fn a_binary_content_only_gives_its_size() {
    let content = read(BINARY).expect("an open vault");
    assert!(matches!(content, Content::Binary(bytes) if bytes.len() == 5));
}

// RG-195 : vide ou fait d'espaces, il manque. Les espaces autour ne comptent pas.
#[test]
fn the_password_is_read_like_ansible_does() {
    assert_eq!(open_with(FILE, ""), Err(State::MissingPassword));
    assert_eq!(open_with(FILE, " \n"), Err(State::MissingPassword));
    let spaced = format!("  {PASSWORD}\n");
    assert_eq!(open_with(FILE, &spaced), text(FILE_TEXT));
}

// Un vault abîmé est signalé même sans mot de passe.
#[test]
fn a_problem_does_not_wait_for_the_password() {
    let cut = &FILE[..FILE.len() / 2];
    assert_eq!(open_with(cut, ""), Err(State::Failed(Problem::Damaged)));
    let other = open_with("bonjour", "");
    assert_eq!(other, Err(State::Failed(Problem::NotAVault)));
    assert_eq!(read(" \n"), Err(State::Nothing));
}

#[test]
fn a_big_vault_is_read() {
    let content = "ligne\n".repeat(200_000);
    assert_eq!(read(&seal(content.as_bytes(), PASSWORD)), text(&content));
}

// F-39, RG-183, RG-185 : un texte et un mot de passe donnent un vault, avec un sel différent à chaque
// fois.
#[test]
fn a_new_vault_needs_a_text_and_a_password() {
    let mut page = Page::default();
    page.follow();
    assert_eq!((&page.state, &*page.encrypted), (&State::Nothing, ""));
    page.write("valeur-fausse");
    assert_eq!(
        (&page.state, &*page.encrypted),
        (&State::MissingPassword, "")
    );
    page.change_password(" faux ");
    assert_eq!(page.state, State::Encrypted);
    assert!(
        page.encrypted
            .starts_with("!vault |\n          $ANSIBLE_VAULT;1.1;AES256\n")
    );
    assert_eq!(page.read_back("faux"), "valeur-fausse");

    let first = page.encrypted.clone();
    page.write("autre");
    assert_eq!(page.read_back("faux"), "autre");
    page.write("valeur-fausse");
    assert_eq!(page.read_back("faux"), "valeur-fausse");
    assert_ne!(page.encrypted, first);
    // Sans texte, il n'y a plus de vault.
    page.write("");
    assert_eq!((&page.state, &*page.encrypted), (&State::Nothing, ""));
}

// F-40, RG-184 : seul un vrai changement chiffre de nouveau.
#[test]
fn the_original_comes_back_with_its_text_and_password() {
    for vault in [FILE, NAMED, UNNAMED, &format!("un: 1\n{NAMED}deux: 2\n")] {
        let mut page = Page::paste(vault, PASSWORD);
        page.follow();
        assert_eq!((&page.state, &*page.encrypted), (&State::Opened, vault));
        let start = page.clear.text.clone();
        page.write("autre");
        assert_eq!(page.state, State::Encrypted);
        assert_ne!(page.encrypted, vault);
        assert_eq!(page.read_back(PASSWORD), "autre");
        page.write(&start);
        assert_eq!((&page.state, &*page.encrypted), (&State::Opened, vault));
        // Un vault existant peut devenir vide.
        page.write("");
        assert_eq!(page.read_back(PASSWORD), "");
    }
}

// F-44, RG-186 : ouvert, le vault suit le mot de passe, avec et sans texte modifié.
#[test]
fn an_opened_vault_follows_its_password() {
    let mut page = Page::paste(FILE, PASSWORD);
    page.change_password("nouveau");
    assert_eq!(page.state, State::NewPassword);
    assert_eq!(page.read_back("nouveau"), FILE_TEXT);
    page.write("autre");
    assert_eq!(page.state, State::NewPassword);
    assert_eq!(page.read_back("nouveau"), "autre");
    // Vidé, le texte et l'ancien vault restent.
    let before = page.encrypted.clone();
    page.change_password(" ");
    assert_eq!(page.state, State::MissingPassword);
    assert_eq!((&*page.clear.text, &page.encrypted), ("autre", &before));
    page.change_password(PASSWORD);
    assert_eq!(page.state, State::Encrypted);
    page.write(FILE_TEXT);
    assert_eq!((&page.state, &*page.encrypted), (&State::Opened, FILE));
}

// RG-186 : avant l'ouverture, un mot de passe corrigé ne chiffre rien.
#[test]
fn a_closed_vault_is_never_encrypted_again() {
    let mut page = Page::paste(FILE, "faut");
    let wrong = State::Failed(Problem::WrongPassword);
    assert_eq!((&page.state, &*page.encrypted), (&wrong, FILE));
    page.change_password("");
    assert_eq!(
        (&page.state, &*page.encrypted),
        (&State::MissingPassword, FILE)
    );
    page.change_password(PASSWORD);
    assert_eq!((&page.state, &*page.encrypted), (&State::Opened, FILE));
    assert!(page.known.made.is_none());
    assert_eq!(page.clear.text, FILE_TEXT);
}

// RG-179, F-44 : un contenu qui n'est pas du texte change de mot de passe sans être abîmé.
#[test]
fn a_binary_content_follows_the_password_too() {
    let mut page = Page::paste(BINARY, PASSWORD);
    let before = read(BINARY);
    page.change_password("nouveau");
    assert_eq!(page.state, State::NewPassword);
    assert_eq!(open_with(&page.encrypted, "nouveau"), before);
    page.change_password(PASSWORD);
    assert_eq!((&page.state, &*page.encrypted), (&State::Opened, BINARY));
}

// RG-187, RG-188 : l'aller-retour est exact, et une ligne ajoutée suit les fins de ligne du vault.
#[test]
fn the_text_comes_back_exactly() {
    for content in [
        "été, œuf, 日本",
        "un\n",
        "un\n\n",
        " un ",
        "\n",
        "un\r\ndeux\n",
    ] {
        let mut page = Page {
            password: PASSWORD.to_owned(),
            ..Page::default()
        };
        page.write(content);
        assert_eq!(page.read_back(PASSWORD), content);
    }
    let mut page = Page::paste(CRLF, PASSWORD);
    assert_eq!(
        (&*page.clear.text, page.clear.is_crlf),
        ("un\ndeux\n", true)
    );
    page.write("un\ndeux\ntrois\n");
    assert_eq!(page.read_back(PASSWORD), "un\r\ndeux\r\ntrois\r\n");
}

// RG-190 : jamais chiffré deux fois, et le vault affiché ne bouge pas.
#[test]
fn a_vault_is_not_encrypted_again() {
    let mut page = Page::paste(NAMED, PASSWORD);
    page.write(FILE);
    assert_eq!(
        (&page.state, &*page.encrypted),
        (&State::AlreadyAVault, NAMED)
    );
    // Un vault dans un vault, fait ailleurs : il peut quand même changer de mot de passe.
    let mut page = Page::paste(&seal(FILE.as_bytes(), PASSWORD), PASSWORD);
    page.change_password("nouveau");
    assert_eq!(page.read_back("nouveau"), FILE);
}

// F-42, RG-191, RG-193 : la forme et l'étiquette changent sans rien chiffrer, même sur un vault fermé.
#[test]
fn the_shape_changes_without_encrypting() {
    let mut page = Page::paste(FILE, "");
    page.shape.label = "prod".to_owned();
    page.follow();
    let labelled = FILE.replace(";1.1;AES256", ";1.2;AES256;prod");
    assert_eq!(page.encrypted, labelled);
    page.change_password(PASSWORD);
    assert_eq!(
        (&page.state, &*page.encrypted),
        (&State::Opened, &*labelled)
    );

    page.write("autre");
    let digits = |page: &Page| pasted_text::find(&page.encrypted).expect("a vault").digits;
    let before = digits(&page);
    page.shape.form = Form::YamlValue;
    page.shape.name = "db".to_owned();
    page.follow();
    assert!(page.encrypted.starts_with("db: !vault |\n"));
    assert_eq!(digits(&page), before);
    // Un nom interdit : le vault affiché ne change pas.
    let shown = page.encrypted.clone();
    page.shape.name = "a b".to_owned();
    page.follow();
    assert_eq!(page.encrypted, shown);
}

// RG-145
#[test]
fn a_cancelled_change_stops() {
    let request = Request::Follow {
        known: Known::default(),
        clear: Some(ClearText::from_content("faux".to_owned())),
        password: PASSWORD.to_owned(),
        shape: Shape::default(),
    };
    assert!(run(request, &cancelled()).is_err());
}
