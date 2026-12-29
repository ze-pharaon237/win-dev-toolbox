//! Le vault et son texte clair, l'un suivant l'autre (F-38 à F-40, F-44). C'est le calcul du thread de
//! l'outil (RG-144). Sans egui (RG-19).

use std::sync::Arc;

use super::{
    clear_text::ClearText,
    encryption::{Sealed, encrypt, new_salt},
    password,
    pasted_text::{self, is_only_a_vault},
    reading::{Content, Problem, open},
    shape::{Original, Shape},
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
    digits: String,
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

/// Pas de `Debug` : ces textes ne doivent jamais finir dans un message (RG-15).
pub enum Request {
    /// « Chiffré » vient de changer.
    Read { encrypted: String, password: String },
    /// Le reste vient de changer.
    Follow {
        known: Known,
        /// `None` : le vault n'est pas ouvert, ou son contenu n'est pas du texte.
        clear: Option<ClearText>,
        password: String,
        shape: Shape,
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
}

pub fn run(request: Request, cancel: &Cancel) -> Result<Report, Cancelled> {
    match request {
        Request::Read {
            encrypted,
            password,
        } => read(encrypted, &password, cancel),
        Request::Follow {
            known,
            clear,
            password,
            shape,
        } => follow(known, clear, password::clean(&password), &shape, cancel),
    }
}

/// F-38 : un vault abîmé est signalé même sans mot de passe, qui ne servirait à rien.
fn read(encrypted: String, password: &str, cancel: &Cancel) -> Result<Report, Cancelled> {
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
        shape: None,
        known,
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
