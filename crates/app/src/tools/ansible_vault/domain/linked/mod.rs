//! Le vault et son texte clair, l'un suivant l'autre (F-38 à F-40, F-44), ou toutes les valeurs d'un
//! YAML (F-45). C'est le calcul du thread de l'outil (RG-144). Sans egui (RG-19).

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::{
    clear_text::ClearText,
    vault::{
        encryption::{Sealed, encrypt, new_salt},
        password,
        pasted_text::{self, is_only_a_vault},
        progress::Progress,
        reading::{Content, Problem, open},
        shape::{Original, Shape},
    },
    yaml::value_list::{Document, List},
};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "linked_test.rs"]
mod linked_test;

/// Un contenu et son mot de passe, sans les espaces autour. Pas de `Debug` (RG-15).
#[derive(PartialEq, Eq)]
#[cfg_attr(test, derive(Debug))]
pub struct Secret {
    pub content: Content,
    pub password: String,
}

/// Un vault chiffré ici.
pub struct Made {
    pub digits: String,
    pub secret: Arc<Secret>,
}

/// Ce que l'outil sait du vault affiché. `Arc` partage un gros texte avec le thread sans le copier.
#[derive(Clone, Default)]
pub struct Known {
    /// Le vault collé. Absent, le vault est créé ici.
    pub original: Option<Arc<Original>>,
    /// Le contenu du vault collé, une fois ouvert.
    pub opened: Option<Arc<Secret>>,
    /// Le dernier chiffrement : il ressert tant que rien ne change (RG-183).
    pub made: Option<Arc<Made>>,
    /// RG-182 : le texte affiché est encore écrit avec `>`.
    pub is_folded: bool,
}

impl Known {
    /// RG-222 : un vault est collé, et son contenu n'est pas connu.
    pub fn is_closed(&self) -> bool {
        self.original.is_some() && self.opened.is_none()
    }
}

/// Ce que je sais des mots de passe avant de lire un nouveau texte. Gardé tel quel d'une ouverture à
/// l'autre, si je le choisis (RG-236) : ces noms sont ceux du fichier.
#[derive(Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(Debug))]
pub struct Passwords {
    /// Celui d'un vault seul.
    pub single: String,
    /// RG-732 : l'étiquette de ce vault. Relue dans le vault à la réouverture.
    #[serde(skip)]
    pub single_label: String,
    /// RG-209 : l'étiquette et le mot de passe de chaque champ, si une liste est affichée.
    pub by_label: Vec<(String, String)>,
}

/// Pas de `Debug` : ces textes ne doivent jamais finir dans un message (RG-15).
pub enum Request {
    /// « Chiffré » vient de changer.
    Read {
        encrypted: String,
        passwords: Passwords,
        progress: Arc<Progress>,
    },
    /// Le reste vient de changer.
    Follow {
        known: Known,
        /// `None` : le vault n'est pas ouvert, ou son contenu n'est pas du texte.
        clear: Option<ClearText>,
        password: String,
        shape: Shape,
    },
    /// Une valeur de la liste ou un mot de passe vient de changer.
    FollowList {
        list: List,
        /// Dans l'ordre des étiquettes.
        passwords: Vec<String>,
        progress: Arc<Progress>,
    },
}

/// RG-201, sans ce que l'interface sait déjà.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// Page vide.
    #[default]
    Nothing,
    MissingPassword,
    /// Le vault collé, non modifié.
    Opened,
    Encrypted,
    /// RG-186
    NewPassword,
    /// RG-190 : « Clair » contient déjà un vault.
    AlreadyAVault,
    Failed(Problem),
    /// RG-206 : aucune valeur de la liste ne s'ouvre. Chacune a son erreur.
    NoneOpened,
}

#[derive(Default)]
pub struct Report {
    pub state: State,
    pub known: Known,
    /// Ce que « Chiffré » doit montrer, s'il change.
    pub encrypted: Option<String>,
    /// Ce que « Clair » doit montrer, si un vault vient d'être lu ou ouvert.
    pub clear: Option<ClearText>,
    /// RG-191, RG-192 : la forme du vault qui vient d'être lu.
    pub shape: Option<Shape>,
    /// F-45 : absente, la page montre un vault seul.
    pub list: Option<List>,
    /// Si un texte vient d'être lu : un mot de passe par étiquette de la liste, ou celui du vault seul.
    pub passwords: Option<Vec<String>>,
}

pub fn run(request: Request, cancel: &Cancel) -> Result<Report, Cancelled> {
    match request {
        Request::Read {
            encrypted,
            passwords,
            progress,
        } => read(encrypted, passwords, &progress, cancel),
        Request::FollowList {
            mut list,
            passwords,
            progress,
        } => {
            let state = list.follow(&passwords, &progress, cancel)?;
            let can_write = !matches!(state, State::AlreadyAVault | State::MissingPassword);
            Ok(Report {
                // RG-186, RG-190 : l'ancien YAML reste affiché, sans pouvoir être copié.
                encrypted: can_write.then(|| list.write()),
                state,
                list: Some(list),
                ..Report::default()
            })
        }
        Request::Follow {
            known,
            clear,
            password,
            shape,
        } => follow(known, clear, password::clean(&password), &shape, cancel),
    }
}

/// RG-181, RG-204 : plusieurs vaults, dont au moins une valeur YAML, donnent une liste.
fn read(
    encrypted: String,
    passwords: Passwords,
    progress: &Progress,
    cancel: &Cancel,
) -> Result<Report, Cancelled> {
    let found = pasted_text::find_all(&encrypted);
    cancel.check()?;
    if found.len() > 1
        && let Some(document) = Document::new(encrypted.clone(), found, cancel)?
    {
        return read_list(List::new(document), passwords, progress, cancel);
    }
    let password = passwords.for_a_single_vault(&encrypted);
    let report = read_single(encrypted, &password, cancel)?;
    Ok(Report {
        passwords: Some(vec![password]),
        ..report
    })
}

impl Passwords {
    pub fn is_empty(&self) -> bool {
        self.single.is_empty() && self.by_label.iter().all(|(_, text)| text.is_empty())
    }

    /// RG-732 : en quittant une liste, celui de la même étiquette, et aucun autre.
    fn for_a_single_vault(self, encrypted: &str) -> String {
        if self.by_label.is_empty() {
            return self.single;
        }
        let label = pasted_text::find(encrypted).map(|pasted| pasted.label);
        let is_same = |(name, _): &&(String, String)| label.as_ref() == Ok(name);
        let own = self.by_label.iter().find(is_same);
        own.map(|(_, text)| text.clone()).unwrap_or_default()
    }
}

fn read_list(
    mut list: List,
    mut known: Passwords,
    progress: &Progress,
    cancel: &Cancel,
) -> Result<Report, Cancelled> {
    // Celui d'un vault seul qui a une étiquette ne sert qu'à elle.
    let has_label = known.by_label.is_empty() && !known.single_label.is_empty();
    if has_label {
        known.by_label = vec![(known.single_label, std::mem::take(&mut known.single))];
    }
    let labels = &list.document.labels;
    let mut passwords: Vec<_> = labels
        .iter()
        .map(|label| {
            let mut known = known.by_label.iter();
            let same = known.find(|(name, _)| *name == label.name);
            same.map(|(_, text)| text.clone()).unwrap_or_default()
        })
        .collect();
    if known.by_label.is_empty() {
        // RG-733 : saisi avant le fichier, il n'a pas encore d'étiquette.
        let field = list.field_for(&known.single, cancel)?;
        if let Some(password) = passwords.get_mut(field) {
            *password = known.single;
        }
    }
    let state = list.follow(&passwords, progress, cancel)?;
    Ok(Report {
        state,
        // RG-226 : aucune valeur n'est encore choisie.
        clear: Some(ClearText::default()),
        shape: Some(Shape::default()),
        list: Some(list),
        passwords: Some(passwords),
        ..Report::default()
    })
}

/// F-38 : un vault abîmé est signalé même sans mot de passe, qui ne servirait à rien.
fn read_single(encrypted: String, password: &str, cancel: &Cancel) -> Result<Report, Cancelled> {
    let empty = |state| Report {
        state,
        clear: Some(ClearText::default()),
        shape: Some(Shape::default()),
        ..Report::default()
    };
    if encrypted.trim().is_empty() {
        return Ok(empty(State::Nothing));
    }
    let pasted = match pasted_text::find(&encrypted) {
        Ok(pasted) => pasted,
        Err(problem) => return Ok(empty(State::Failed(problem))),
    };
    cancel.check()?;
    if Sealed::parse(&pasted.digits).is_none() {
        return Ok(empty(State::Failed(Problem::Damaged)));
    }
    let original = Original::new(encrypted, pasted);
    let shape = original.shape.clone();
    let known = Known {
        is_folded: is_folded(&original),
        original: Some(Arc::new(original)),
        ..Known::default()
    };
    let report = follow(known, None, password::clean(password), &shape, cancel)?;
    Ok(Report {
        // RG-177 : sans contenu à montrer, « Clair » est vide.
        clear: Some(report.clear.unwrap_or_default()),
        shape: Some(shape),
        // Le texte collé reste tel quel.
        encrypted: None,
        ..report
    })
}

fn is_folded(original: &Original) -> bool {
    let block = original.pasted.block.as_ref();
    block.is_some_and(|block| block.is_folded)
}

/// Met le vault à jour. Rien n'est chiffré si le contenu et le mot de passe n'ont pas changé.
fn follow(
    mut known: Known,
    clear: Option<ClearText>,
    password: &str,
    shape: &Shape,
    cancel: &Cancel,
) -> Result<Report, Cancelled> {
    let mut shown = None;
    let state = if known.is_closed() {
        match open_original(&known, password, cancel)? {
            Ok(None) => State::MissingPassword,
            Ok(Some(content)) => {
                let secret = Secret {
                    content,
                    password: password.to_owned(),
                };
                shown = Some(match &secret.content {
                    Content::Text(text) => ClearText::from_content(text.clone()),
                    Content::Binary(_) => ClearText::default(),
                });
                known.opened = Some(Arc::new(secret));
                State::Opened
            }
            Err(problem) => State::Failed(problem),
        }
    } else {
        encrypt_changes(&mut known, clear, password, cancel)?
    };
    let original = known.original.as_deref();
    let digits = match &state {
        // RG-186, RG-190 : l'ancien vault reste affiché, sans pouvoir être copié.
        State::MissingPassword if !known.is_closed() => None,
        State::AlreadyAVault => None,
        State::Nothing => {
            return Ok(Report {
                encrypted: Some(String::new()),
                ..Report::default()
            });
        }
        State::Encrypted | State::NewPassword => known.made.as_ref().map(|made| &made.digits),
        // RG-193 : l'étiquette d'un vault fermé se change aussi.
        _ => original.map(|original| &original.pasted.digits),
    };
    let encrypted = digits
        .filter(|_| shape.is_allowed(original))
        .map(|digits| shape.write(digits, original));
    if encrypted.is_some()
        && let (Some(digits), Some(original)) = (digits, original)
    {
        known.is_folded = is_folded(original) && shape.keeps_writing(digits, original);
    }
    Ok(Report {
        state,
        encrypted,
        clear: shown,
        known,
        ..Report::default()
    })
}

/// `None` : il manque le mot de passe.
fn open_original(
    known: &Known,
    password: &str,
    cancel: &Cancel,
) -> Result<Result<Option<Content>, Problem>, Cancelled> {
    let Some(original) = known.original.as_ref().filter(|_| !password.is_empty()) else {
        return Ok(Ok(None));
    };
    Ok(open(&original.pasted.digits, password, cancel)?.map(Some))
}

/// RG-183 à RG-186 : le vault suit le texte clair et le mot de passe.
fn encrypt_changes(
    known: &mut Known,
    clear: Option<ClearText>,
    password: &str,
    cancel: &Cancel,
) -> Result<State, Cancelled> {
    let typed = clear.map(ClearText::into_content);
    // RG-185
    if known.opened.is_none() && typed.as_deref().unwrap_or_default().is_empty() {
        return Ok(State::Nothing);
    }
    if password.is_empty() {
        return Ok(State::MissingPassword);
    }
    let opened = known.opened.as_deref();
    let bytes = match (&typed, opened) {
        (Some(text), _) => text.as_bytes(),
        // RG-179 : un contenu qui n'est pas du texte peut changer de mot de passe.
        (None, Some(secret)) => secret.content.as_bytes(),
        (None, None) => return Ok(State::Nothing),
    };
    let is_same = |secret: &Secret| secret.content.as_bytes() == bytes;
    let has_original_content = opened.is_some_and(is_same);
    let has_new_password = opened.is_some_and(|secret| secret.password != password);
    // RG-184
    if has_original_content && !has_new_password {
        return Ok(State::Opened);
    }
    // RG-190. Le contenu d'un vault collé peut être un vault : il change seulement de mot de passe.
    if !has_original_content && typed.as_deref().is_some_and(is_only_a_vault) {
        return Ok(State::AlreadyAVault);
    }
    let is_ready = known
        .made
        .as_ref()
        .is_some_and(|made| made.secret.password == password && is_same(&made.secret));
    if !is_ready {
        let digits = encrypt(bytes, password, &new_salt(), cancel)?;
        let content = match typed {
            Some(text) => Content::Text(text),
            None => Content::Binary(bytes.to_vec()),
        };
        let secret = Arc::new(Secret {
            content,
            password: password.to_owned(),
        });
        known.made = Some(Arc::new(Made { digits, secret }));
    }
    Ok(if has_new_password {
        State::NewPassword
    } else {
        State::Encrypted
    })
}
