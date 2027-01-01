//! Refaire le token quand l'en-tête, le contenu, l'algorithme, le secret ou la clé change (F-25, F-30).
//! Sans egui (RG-19).

use super::{
    analysis::{Edited, Field, Opened, Report, Text, describe, open},
    signing::{
        algorithm::{self, Algorithm, Announced, Named},
        credentials::Credentials,
        signature::Origin,
    },
    token::{
        self,
        dates::CLAIMS,
        json::{self, Checked},
    },
};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "linked_test.rs"]
mod linked_test;

/// RG-110 : le contenu créé pour un en-tête seul.
const EMPTY_CONTENT: &str = "{}";

/// `shown` est le token affiché, déjà nettoyé.
pub fn follow(
    shown: &str,
    mut edited: Edited,
    credentials: &Credentials,
    cancel: &Cancel,
) -> Result<Report, Cancelled> {
    let is_content_created = complete(&mut edited, shown.is_empty(), cancel)?;
    let is_incomplete = shown.is_empty() && has_blank(&edited);
    let announced = algorithm::announced(&edited.header.text, cancel)?;
    let base_text = token::clean(&edited.base);
    let base = open(&base_text, cancel)?;

    let new = if is_incomplete {
        None
    } else {
        rebuild(shown, &base, &edited, announced, credentials, cancel)?
    };
    let header = field(edited.header, is_incomplete, &[], cancel)?;
    let content = match edited.content {
        Some(content) => field(content, is_incomplete, &CLAIMS, cancel)?,
        None => Field::default(),
    };
    let algorithm = (header.error.is_none() && !is_incomplete).then_some(announced.algorithm);
    let report = Report {
        algorithm,
        is_content_created,
        header,
        content,
        ..Report::default()
    };
    let Some(new) = new else {
        // RG-93 : le token affiché reste au dernier état correct. Le secret, lui, a pu changer.
        let opened = open(shown, cancel)?;
        let origin = if shown == base_text && !edited.is_base_signed_here {
            Origin::Mine
        } else if !base.signature().is_empty()
            && shown != base_text
            && opened.signature() == base.signature()
        {
            Origin::MadeWithOldSignature
        } else {
            Origin::Made
        };
        return Ok(Report {
            problem: opened.problem,
            signature: opened.assess(credentials, origin, cancel)?,
            up_to_date: is_incomplete,
            ..report
        });
    };
    // Rien n'a changé : le token de départ revient tel quel, espaces compris (RG-109).
    let token = new.token.unwrap_or(edited.base);
    let cleaned = token::clean(&token);
    let opened = open(&cleaned, cancel)?;
    Ok(Report {
        problem: opened.problem,
        signature: opened.assess(credentials, new.origin, cancel)?,
        is_signed: new.is_signed,
        up_to_date: true,
        token: Some(token),
        ..report
    })
}

fn is_blank(text: &Text) -> bool {
    text.text.trim_start().is_empty()
}

fn has_blank(edited: &Edited) -> bool {
    is_blank(&edited.header) || edited.content.as_ref().is_some_and(is_blank)
}

/// Écrit ce qui a été choisi dans la liste ou dans « Dates », et complète une page vide (RG-110).
/// Rend vrai si le contenu vient d'être créé.
fn complete(edited: &mut Edited, is_new_page: bool, cancel: &Cancel) -> Result<bool, Cancelled> {
    let mut is_content_created = false;
    if let Some(content) = &mut edited.content {
        if let Some((lifetime, now)) = edited.lifetime {
            if is_blank(content) {
                EMPTY_CONTENT.clone_into(&mut content.text);
            }
            if json::check(&content.text, cancel)? == Checked::Object {
                content.text = lifetime.write(&content.text, now, cancel)?;
                content.format = true;
            }
        } else if is_new_page
            && edited.creates_content
            && is_blank(content)
            && !is_blank(&edited.header)
        {
            EMPTY_CONTENT.clone_into(&mut content.text);
            content.format = true;
            is_content_created = true;
        }
    }
    let has_content = edited.content.as_ref().is_some_and(|text| !is_blank(text));
    let header = &mut edited.header;
    if is_new_page && has_content && is_blank(header) {
        header.text = algorithm::new_header(edited.algorithm.unwrap_or_default());
        header.format = true;
    } else if let Some(algorithm) = edited.algorithm
        && json::check(&header.text, cancel)? == Checked::Object
    {
        header.text = algorithm::write(&header.text, algorithm, cancel)?;
        header.format = true;
    }
    Ok(is_content_created)
}

fn field(
    edited: Text,
    may_be_blank: bool,
    wanted: &[&'static str],
    cancel: &Cancel,
) -> Result<Field, Cancelled> {
    // Dans une page sans token, un champ vide n'est pas une erreur.
    if may_be_blank && is_blank(&edited) {
        return Ok(Field::default());
    }
    describe(edited.text, edited.format, wanted, cancel)
}

/// Le token qui correspond au JSON.
struct New {
    /// `None` : c'est le token de départ, sans aucun changement.
    token: Option<String>,
    origin: Origin,
    is_signed: bool,
}

/// `None` si le JSON n'est pas correct, ou si le token est chiffré (RG-101).
fn rebuild(
    shown: &str,
    base: &Opened<'_>,
    edited: &Edited,
    announced: Announced,
    credentials: &Credentials,
    cancel: &Cancel,
) -> Result<Option<New>, Cancelled> {
    let original = base.header.as_deref();
    let Some(header) = part(original, base.parts[0], &edited.header.text, cancel)? else {
        return Ok(None);
    };
    let content = match &edited.content {
        // RG-72 : il n'est pas modifiable.
        None => Part::Same(base.parts[1]),
        Some(content) => {
            let original = base.content.as_deref();
            let original = original.and_then(|bytes| std::str::from_utf8(bytes).ok());
            match part(original, base.parts[1], &content.text, cancel)? {
                Some(content) => content,
                None => return Ok(None),
            }
        }
    };
    let is_same = matches!((&header, &content), (Part::Same(_), Part::Same(_)));
    if edited.content.is_none() && base.is_encrypted() && !is_same {
        return Ok(None);
    }

    let input = format!("{}.{}", header.text(), content.text());
    // RG-107 : un token collé et non modifié n'est signé que si je le demande.
    let signs = !is_same || edited.is_base_signed_here || edited.signs;
    if signs {
        let signature = match announced.algorithm {
            // RG-91 : trois parties, la dernière vide, sans demander de clé.
            Named::Known(Algorithm::None) => Some(String::new()),
            Named::Known(algorithm) => sign(shown, &input, algorithm, credentials, cancel)?,
            Named::Unsupported | Named::Missing => None,
        };
        if let Some(signature) = signature {
            return Ok(Some(New {
                is_signed: !signature.is_empty(),
                token: Some(format!("{input}.{signature}")),
                origin: Origin::Made,
            }));
        }
    }
    if is_same {
        return Ok(Some(New {
            token: None,
            origin: if edited.is_base_signed_here {
                Origin::Made
            } else {
                Origin::Mine
            },
            is_signed: false,
        }));
    }
    // RG-106 : l'ancienne signature reste. RG-111 : un token généré n'en a pas.
    let old = base.signature();
    Ok(Some(New {
        token: Some(format!("{input}.{old}")),
        origin: if old.is_empty() {
            Origin::Made
        } else {
            Origin::MadeWithOldSignature
        },
        is_signed: false,
    }))
}

/// La signature du nouveau token, ou `None` sans clé qui permette de signer (RG-106, RG-111).
fn sign(
    shown: &str,
    input: &str,
    algorithm: Algorithm,
    credentials: &Credentials,
    cancel: &Cancel,
) -> Result<Option<String>, Cancelled> {
    let Ok(Some(credential)) = credentials.for_algorithm(algorithm) else {
        return Ok(None);
    };
    // RG-171 : le token affiché est déjà le bon, il garde sa signature. Une signature `PS…` contient
    // une part de hasard, et changerait sinon à chaque calcul.
    if let Some((same, signature)) = shown.rsplit_once('.')
        && same == input
        && credential.verifies(algorithm, input, signature, cancel)?
    {
        return Ok(Some(signature.to_owned()));
    }
    match credential.sign(algorithm, input, cancel)? {
        Some(bytes) => token::encode(&bytes, cancel).map(Some),
        None => Ok(None),
    }
}

/// Une partie du nouveau token.
enum Part<'a> {
    /// Celle du token de départ, à l'octet près.
    Same(&'a str),
    New(String),
}

impl Part<'_> {
    fn text(&self) -> &str {
        match self {
            Self::Same(text) => text,
            Self::New(text) => text,
        }
    }
}

/// RG-94, RG-109 : un JSON dont seule la mise en forme a changé garde sa partie d'origine. Sinon, il
/// est encodé sans sa mise en forme. `None` si ce n'est pas un objet.
fn part<'a>(
    original: Option<&str>,
    written: &'a str,
    edited: &str,
    cancel: &Cancel,
) -> Result<Option<Part<'a>>, Cancelled> {
    let checked = json::check(edited, cancel)?;
    if matches!(checked, Checked::Invalid(_)) {
        return Ok(None);
    }
    let compact = json::compact(edited, cancel)?;
    if let Some(original) = original
        && !matches!(json::check(original, cancel)?, Checked::Invalid(_))
        && json::compact(original, cancel)? == compact
    {
        return Ok(Some(Part::Same(written)));
    }
    if checked != Checked::Object {
        return Ok(None);
    }
    token::encode(compact.as_bytes(), cancel).map(|text| Some(Part::New(text)))
}
