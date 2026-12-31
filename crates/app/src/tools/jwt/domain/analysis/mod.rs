//! Ce que fait le thread de calcul : lire un token, contrôler et mettre en forme son JSON.
//! Un JSON modifié passe par `linked.rs`, qui refait le token. Sans egui (RG-19).

use serde::{Deserialize, Serialize};

use super::{
    linked,
    signing::{
        algorithm::{self, Algorithm, Announced, Named},
        credentials::Credentials,
        key::KeyNotes,
        secret::{Secret, SecretNotes},
        signature::{self, Origin, Signature},
    },
    token::{
        self,
        dates::{CLAIMS, DateMark, Lifetime},
        json::{self, Checked, Position},
    },
};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "analysis_test.rs"]
mod analysis_test;

/// Un token signé, et un token chiffré (RG-101).
const SIGNED_PARTS: usize = 3;
const ENCRYPTED_PARTS: usize = 5;

/// Une copie de ce qui est à l'écran.
pub struct Request {
    pub token: String,
    pub secret: Secret,
    /// L'algorithme affiché, quand l'en-tête n'en dit rien.
    pub listed: Named,
    /// `None` : l'en-tête et le contenu sont à lire dans le token.
    pub edited: Option<Edited>,
}

/// Un JSON modifié à la main : le token doit le suivre (RG-89).
#[derive(Default)]
pub struct Edited {
    /// Le token dont vient ce JSON, avant toute modification. Vide pour un token généré.
    pub base: String,
    /// `base` a été signé par l'outil : il le sera de nouveau si le secret change (RG-105).
    pub is_base_signed_here: bool,
    pub header: Text,
    /// `None` si le contenu n'est pas du JSON : il n'est pas modifiable (RG-72).
    pub content: Option<Text>,
    /// RG-90 : choisi dans la liste, à écrire dans l'en-tête.
    pub algorithm: Option<Algorithm>,
    /// RG-126 : choisi dans « Dates », et l'heure de ce choix.
    pub lifetime: Option<(Lifetime, i64)>,
    /// RG-107 : « Signer avec cette clé ».
    pub signs: bool,
    /// RG-110 : je viens de modifier l'en-tête. Sans contenu, il en reçoit un vide.
    pub creates_content: bool,
}

#[derive(Default)]
pub struct Text {
    pub text: String,
    /// RG-113, RG-114 : vient d'être collé, ou le bouton a été cliqué.
    pub format: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Header,
    Content,
    Signature,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// Le nombre de parties trouvées.
    PartCount(usize),
    NotBase64(Part),
    /// Des octets qui ne forment pas un texte.
    HeaderNotText,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContentKind {
    #[default]
    Json,
    /// RG-72 : du texte, mais pas du JSON.
    Text,
    /// RG-72 : pas lisible comme du texte. Sa taille en octets.
    Binary(usize),
    /// RG-101
    Encrypted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsonError {
    /// RG-93
    At(Position),
    NotAnObject,
}

/// Ce qu'il faut savoir d'un des deux JSON.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Field {
    /// Le texte à afficher, s'il change.
    pub text: Option<String>,
    pub error: Option<JsonError>,
    /// RG-71
    pub duplicate: Option<(usize, usize)>,
    pub dates: Vec<DateMark>,
    /// fix-0016 : sa taille sans la mise en forme, celle qu'il a dans le token. Vide si ce n'est pas du JSON.
    pub compact_size: Option<usize>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Le token à afficher, s'il change.
    pub token: Option<String>,
    /// L'outil vient de signer ce token.
    pub is_signed: bool,
    pub problem: Option<Problem>,
    pub signature: Option<Signature>,
    /// Ce qu'annonce l'en-tête, s'il est lisible (RG-90).
    pub algorithm: Option<Named>,
    pub secret: SecretNotes,
    /// RG-85 à RG-88
    pub key: KeyNotes,
    /// RG-110 : le contenu vide vient d'être créé.
    pub is_content_created: bool,
    /// RG-93 : le token correspond à l'en-tête et au contenu affichés.
    pub up_to_date: bool,
    pub header: Field,
    pub content: Field,
    pub kind: ContentKind,
}

pub fn run(request: Request, cancel: &Cancel) -> Result<Report, Cancelled> {
    let Request {
        token,
        secret,
        listed,
        edited,
    } = request;
    let token = token::clean(&token);
    let credentials = Credentials::from(secret);
    let mut report = match edited {
        None => read(&token, &credentials, cancel)?,
        Some(edited) => linked::follow(&token, edited, &credentials, cancel)?,
    };
    // RG-87 : ce qui est demandé dépend de l'algorithme.
    let algorithm = match report.algorithm.unwrap_or(listed) {
        Named::Known(algorithm) => algorithm,
        Named::Unsupported | Named::Missing => Algorithm::None,
    };
    (report.secret, report.key) = credentials.notes(algorithm);
    Ok(report)
}

/// Un token décodé. Une partie illisible est vide.
#[derive(Default)]
pub struct Opened<'a> {
    pub count: usize,
    /// Les parties telles qu'elles sont écrites.
    pub parts: [&'a str; SIGNED_PARTS],
    pub problem: Option<Problem>,
    pub header: Option<String>,
    pub content: Option<Vec<u8>>,
}

impl Opened<'_> {
    pub fn is_encrypted(&self) -> bool {
        self.count == ENCRYPTED_PARTS
    }

    /// Vide si le token n'a pas trois parties.
    pub fn signature(&self) -> &str {
        if self.count == SIGNED_PARTS {
            self.parts[2]
        } else {
            ""
        }
    }

    pub fn announced(&self, cancel: &Cancel) -> Result<Announced, Cancelled> {
        algorithm::announced(self.header.as_deref().unwrap_or_default(), cancel)
    }

    /// RG-76 : l'état de la signature, si le token en a une.
    pub fn assess(
        &self,
        credentials: &Credentials,
        origin: Origin,
        cancel: &Cancel,
    ) -> Result<Option<Signature>, Cancelled> {
        if self.count != SIGNED_PARTS {
            return Ok(None);
        }
        let [header, content, signature] = self.parts;
        let input = format!("{header}.{content}");
        let announced = self.announced(cancel)?;
        signature::assess(&input, signature, announced, credentials, origin, cancel).map(Some)
    }
}

/// `token` est déjà nettoyé (RG-69).
pub fn open<'a>(token: &'a str, cancel: &Cancel) -> Result<Opened<'a>, Cancelled> {
    if token.is_empty() {
        return Ok(Opened::default());
    }
    let count = token.bytes().filter(|byte| *byte == b'.').count() + 1;
    let mut parts = token.splitn(SIGNED_PARTS, '.');
    let parts = [(); SIGNED_PARTS].map(|()| parts.next().unwrap_or_default());
    let [header, content, signature] = parts;
    let mut opened = Opened {
        count,
        parts,
        ..Opened::default()
    };

    let bytes = token::decode(header, cancel)?;
    let mut problem = match bytes.map(String::from_utf8) {
        None => Some(Problem::NotBase64(Part::Header)),
        Some(Err(_)) => Some(Problem::HeaderNotText),
        Some(Ok(text)) => {
            opened.header = Some(text);
            None
        }
    };
    if !opened.is_encrypted() {
        opened.content = token::decode(content, cancel)?;
        if opened.content.is_none() {
            problem = problem.or(Some(Problem::NotBase64(Part::Content)));
        }
    }
    if count == SIGNED_PARTS {
        if token::decode(signature, cancel)?.is_none() {
            problem = problem.or(Some(Problem::NotBase64(Part::Signature)));
        }
    } else if !opened.is_encrypted() {
        // Le nombre de parties explique tout le reste. Seul un vrai JSON est encore affiché.
        problem = Some(Problem::PartCount(count));
        let header = opened.header.take();
        opened.header = keep_json(header, cancel)?;
        let content = opened.content.take().map(String::from_utf8);
        let content = content.and_then(Result::ok);
        opened.content = keep_json(content, cancel)?.map(String::into_bytes);
    }
    opened.problem = problem;
    Ok(opened)
}

fn keep_json(text: Option<String>, cancel: &Cancel) -> Result<Option<String>, Cancelled> {
    let Some(text) = text else { return Ok(None) };
    let is_object = json::check(&text, cancel)? == Checked::Object;
    Ok(is_object.then_some(text))
}

/// L'en-tête et le contenu viennent du token.
fn read(token: &str, credentials: &Credentials, cancel: &Cancel) -> Result<Report, Cancelled> {
    let opened = open(token, cancel)?;
    let algorithm = match &opened.header {
        Some(_) => Some(opened.announced(cancel)?.algorithm),
        None => None,
    };
    let mut report = Report {
        problem: opened.problem,
        signature: opened.assess(credentials, Origin::Mine, cancel)?,
        algorithm,
        up_to_date: true,
        ..Report::default()
    };
    let is_encrypted = opened.is_encrypted();
    report.header = match opened.header {
        Some(text) => describe(text, true, &[], cancel)?,
        None => blank(),
    };
    report.content = blank();
    if is_encrypted {
        report.kind = ContentKind::Encrypted;
    } else if let Some(bytes) = opened.content {
        let size = bytes.len();
        match String::from_utf8(bytes) {
            Ok(text) if !text.contains(is_unreadable) => {
                let is_json = !matches!(json::check(&text, cancel)?, Checked::Invalid(_));
                if is_json {
                    report.content = describe(text, true, &CLAIMS, cancel)?;
                } else {
                    report.kind = ContentKind::Text;
                    report.content.text = Some(text);
                }
            }
            _ => report.kind = ContentKind::Binary(size),
        }
    }
    Ok(report)
}

/// Un caractère de contrôle ne s'affiche pas : ce n'est pas un texte.
fn is_unreadable(letter: char) -> bool {
    letter.is_control() && !matches!(letter, '\n' | '\r' | '\t')
}

fn blank() -> Field {
    Field {
        text: Some(String::new()),
        ..Field::default()
    }
}

/// Contrôle un JSON, le met en forme si demandé, puis relève ses dates et ses doublons.
pub fn describe(
    text: String,
    format: bool,
    wanted: &[&'static str],
    cancel: &Cancel,
) -> Result<Field, Cancelled> {
    let error = match json::check(&text, cancel)? {
        Checked::Object => None,
        Checked::Other => Some(JsonError::NotAnObject),
        Checked::Invalid(_) if text.trim().is_empty() => Some(JsonError::NotAnObject),
        // RG-114 : un JSON incorrect n'est pas touché.
        Checked::Invalid(position) => {
            return Ok(Field {
                error: Some(JsonError::At(position)),
                text: format.then_some(text),
                ..Field::default()
            });
        }
    };
    if text.trim().is_empty() {
        return Ok(Field {
            error,
            text: format.then_some(text),
            ..Field::default()
        });
    }
    let text = if format {
        json::pretty(&text, cancel)?.unwrap_or(text)
    } else {
        text
    };
    let findings = json::inspect(&text, wanted, cancel)?;
    Ok(Field {
        error,
        duplicate: findings.duplicate,
        compact_size: Some(findings.compact_size),
        dates: findings.members.into_iter().map(DateMark::from).collect(),
        text: format.then_some(text),
    })
}
