//! Tout ce que la page contient, quand il passe dans le cache et en revient (RG-210). Sans egui
//! (RG-19).

use std::{collections::HashMap, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::{
    core::worker::Cancel,
    tools::ansible_vault::domain::{
        linked::{Known, Made, Secret},
        vault::{
            pasted_text,
            reading::{Content, Problem},
            shape::Original,
        },
        yaml::value_list::{Document, List, OpenedValue, Value},
    },
};

#[cfg(test)]
#[path = "page_content_test.rs"]
mod page_content_test;

/// Pas de `Debug` : ces textes ne doivent jamais finir dans un message (RG-15).
#[derive(Default)]
pub struct PageContent {
    pub encrypted: String,
    pub clear: String,
    pub label: String,
    pub name: String,
    pub known: Known,
    /// RG-199
    pub saved: Option<Arc<Secret>>,
    pub list: Option<List>,
}

/// Le contenu sans les mots de passe, qui restent en mémoire (RG-196) : seule leur place est écrite.
/// Un nombre désigne un secret ou un mot de passe par sa place dans sa table.
#[derive(Serialize, Deserialize)]
struct Stored {
    encrypted: String,
    clear: String,
    label: String,
    name: String,
    secrets: Vec<StoredSecret>,
    /// Le texte du vault collé. Le relire est rapide : ce qu'on y a trouvé n'est pas écrit.
    original: Option<String>,
    opened: Option<usize>,
    made: Option<StoredMade>,
    is_folded: bool,
    saved: Option<usize>,
    list: Option<StoredList>,
}

#[derive(Serialize, Deserialize)]
struct StoredSecret {
    content: Content,
    password: usize,
}

#[derive(Serialize, Deserialize)]
struct StoredMade {
    digits: String,
    secret: usize,
}

#[derive(Serialize, Deserialize)]
struct StoredList {
    text: String,
    kept: Vec<usize>,
    tried: Vec<usize>,
    values: Vec<StoredValue>,
}

#[derive(Serialize, Deserialize)]
struct StoredValue {
    /// Le secret, puis le champ qui l'a ouvert.
    opened: Option<(usize, usize)>,
    typed: Option<String>,
    made: Option<StoredMade>,
    is_changed: bool,
    holds_a_vault: bool,
    copied: Option<usize>,
    problem: Option<Problem>,
}

/// Range chaque secret et chaque mot de passe une seule fois.
#[derive(Default)]
struct Tables {
    secrets: Vec<StoredSecret>,
    /// L'adresse d'un secret partagé, et sa place.
    places: HashMap<*const Secret, usize>,
    passwords: Vec<String>,
    password_places: HashMap<String, usize>,
}

impl Tables {
    fn password(&mut self, password: &str) -> usize {
        if let Some(place) = self.password_places.get(password) {
            return *place;
        }
        let place = self.passwords.len();
        self.passwords.push(password.to_owned());
        self.password_places.insert(password.to_owned(), place);
        place
    }

    fn secret(&mut self, secret: &Arc<Secret>) -> usize {
        if let Some(place) = self.places.get(&Arc::as_ptr(secret)) {
            return *place;
        }
        let stored = StoredSecret {
            content: match &secret.content {
                Content::Text(text) => Content::Text(text.clone()),
                Content::Binary(bytes) => Content::Binary(bytes.clone()),
            },
            password: self.password(&secret.password),
        };
        let place = self.secrets.len();
        self.secrets.push(stored);
        self.places.insert(Arc::as_ptr(secret), place);
        place
    }

    fn made(&mut self, made: &Made) -> StoredMade {
        StoredMade {
            digits: made.digits.clone(),
            secret: self.secret(&made.secret),
        }
    }

    fn list(&mut self, list: &List) -> StoredList {
        StoredList {
            text: list.document.text.clone(),
            kept: list.kept.iter().map(|text| self.password(text)).collect(),
            tried: list.tried.iter().map(|text| self.password(text)).collect(),
            values: list.values.iter().map(|value| self.value(value)).collect(),
        }
    }

    fn value(&mut self, value: &Value) -> StoredValue {
        let opened = value.opened.as_ref();
        StoredValue {
            opened: opened.map(|opened| (self.secret(&opened.secret), opened.field)),
            typed: value.typed.as_deref().map(str::to_owned),
            made: value.made.as_ref().map(|made| self.made(made)),
            is_changed: value.is_changed,
            holds_a_vault: value.holds_a_vault,
            copied: value.copied.as_ref().map(|secret| self.secret(secret)),
            problem: value.problem.clone(),
        }
    }
}

impl PageContent {
    /// Ce qui peut être chiffré puis écrit, et les mots de passe, à garder en mémoire.
    pub fn to_bytes(&self) -> serde_json::Result<(Vec<u8>, Vec<String>)> {
        let mut tables = Tables::default();
        let Known {
            original,
            opened,
            made,
            is_folded,
        } = &self.known;
        let mut stored = Stored {
            encrypted: self.encrypted.clone(),
            clear: self.clear.clone(),
            label: self.label.clone(),
            name: self.name.clone(),
            secrets: Vec::new(),
            original: original.as_ref().map(|original| original.text.clone()),
            opened: opened.as_ref().map(|secret| tables.secret(secret)),
            made: made.as_ref().map(|made| tables.made(made)),
            is_folded: *is_folded,
            saved: self.saved.as_ref().map(|secret| tables.secret(secret)),
            list: self.list.as_ref().map(|list| tables.list(list)),
        };
        stored.secrets = tables.secrets;
        Ok((serde_json::to_vec(&stored)?, tables.passwords))
    }

    /// `None` si ces octets ne sont pas ceux de `to_bytes`.
    pub fn from_bytes(bytes: &[u8], passwords: &[String]) -> Option<Self> {
        let stored: Stored = serde_json::from_slice(bytes).ok()?;
        let secrets = stored.secrets.into_iter().map(|secret| {
            Some(Arc::new(Secret {
                content: secret.content,
                password: passwords.get(secret.password)?.clone(),
            }))
        });
        let secrets: Vec<_> = secrets.collect::<Option<_>>()?;
        let original = match stored.original {
            Some(text) => {
                let pasted = pasted_text::find(&text).ok()?;
                Some(Arc::new(Original::new(text, pasted)))
            }
            None => None,
        };
        Some(Self {
            encrypted: stored.encrypted,
            clear: stored.clear,
            label: stored.label,
            name: stored.name,
            known: Known {
                original,
                opened: find(stored.opened, &secrets)?,
                made: remake(stored.made, &secrets)?,
                is_folded: stored.is_folded,
            },
            saved: find(stored.saved, &secrets)?,
            list: match stored.list {
                Some(list) => Some(rebuild(list, &secrets, passwords)?),
                None => None,
            },
        })
    }
}

/// `None` : cette place n'existe pas. `Some(None)` : il n'y avait pas de secret.
fn find(place: Option<usize>, secrets: &[Arc<Secret>]) -> Option<Option<Arc<Secret>>> {
    match place {
        Some(place) => Some(Some(Arc::clone(secrets.get(place)?))),
        None => Some(None),
    }
}

fn remake(made: Option<StoredMade>, secrets: &[Arc<Secret>]) -> Option<Option<Arc<Made>>> {
    let Some(StoredMade { digits, secret }) = made else {
        return Some(None);
    };
    let secret = Arc::clone(secrets.get(secret)?);
    Some(Some(Arc::new(Made { digits, secret })))
}

fn rebuild(stored: StoredList, secrets: &[Arc<Secret>], passwords: &[String]) -> Option<List> {
    let found = pasted_text::find_all(&stored.text);
    let document = Document::new(stored.text, found, &Cancel::default()).ok()??;
    let labels = document.labels.len();
    let texts = |places: Vec<usize>| -> Option<Vec<String>> {
        let texts = places
            .into_iter()
            .map(|place| passwords.get(place).cloned());
        texts.collect()
    };
    let values = stored.values.into_iter().map(|value| {
        let opened = match value.opened {
            Some((_, field)) if field >= labels => return None,
            Some((secret, field)) => Some(OpenedValue {
                secret: Arc::clone(secrets.get(secret)?),
                field,
            }),
            None => None,
        };
        Some(Value {
            opened,
            typed: value.typed.map(Arc::from),
            made: remake(value.made, secrets)?,
            is_changed: value.is_changed,
            holds_a_vault: value.holds_a_vault,
            copied: find(value.copied, secrets)?,
            problem: value.problem,
        })
    });
    let list = List {
        values: values.collect::<Option<_>>()?,
        kept: texts(stored.kept)?,
        tried: texts(stored.tried)?,
        ..List::new(document)
    };
    let is_complete = list.values.len() == list.document.entries.len() && list.kept.len() == labels;
    is_complete.then_some(list)
}
