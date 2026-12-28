//! Ce que fait le thread de calcul : lire un token, contrôler et mettre en forme son JSON.
//! Sans egui (RG-19).

use super::{
    dates::{CLAIMS, DateMark},
    json::{self, Checked, Position},
    token,
};
use crate::core::worker::{Cancel, Cancelled};

#[cfg(test)]
#[path = "analysis_test.rs"]
mod analysis_test;

const ALGORITHM: &str = "alg";
/// Un token signé, et un token chiffré (RG-101).
const SIGNED_PARTS: usize = 3;
const ENCRYPTED_PARTS: usize = 5;

/// Une copie de ce qui est à l'écran.
pub struct Request {
    pub token: String,
    /// `None` : l'en-tête et le contenu sont à lire dans le token.
    pub edited: Option<Edited>,
}

/// Un JSON modifié à la main, à contrôler et à comparer au token.
pub struct Edited {
    pub header: Text,
    /// `None` si le contenu n'est pas du JSON : il n'est pas modifiable (RG-72).
    pub content: Option<Text>,
}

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

/// L'état de la signature. Les autres états arrivent avec la vérification (livraison 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signature {
    NotVerified,
    /// RG-77 : `alg: none`, ou signature vide.
    Unsigned,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub problem: Option<Problem>,
    pub signature: Option<Signature>,
    /// RG-93 : le token correspond à l'en-tête et au contenu affichés.
    pub up_to_date: bool,
    pub header: Field,
    pub content: Field,
    pub kind: ContentKind,
}

pub fn run(request: Request, cancel: &Cancel) -> Result<Report, Cancelled> {
    let Request { token, edited } = request;
    let opened = open(&token::clean(&token), cancel)?;
    match edited {
        None => read(opened, cancel),
        Some(edited) => compare(&opened, edited, cancel),
    }
}

/// Un token décodé. Une partie illisible est vide.
#[derive(Default)]
struct Opened {
    is_empty: bool,
    problem: Option<Problem>,
    signature: Option<Signature>,
    header: Option<String>,
    content: Option<Vec<u8>>,
    is_encrypted: bool,
}

fn open(token: &str, cancel: &Cancel) -> Result<Opened, Cancelled> {
    if token.is_empty() {
        return Ok(Opened {
            is_empty: true,
            ..Opened::default()
        });
    }
    let count = token.bytes().filter(|byte| *byte == b'.').count() + 1;
    let mut parts = token.splitn(SIGNED_PARTS, '.');
    let mut next = || parts.next().unwrap_or_default();
    let (header, content, signature) = (next(), next(), next());
    let mut opened = Opened {
        is_encrypted: count == ENCRYPTED_PARTS,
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
    if !opened.is_encrypted {
        opened.content = token::decode(content, cancel)?;
        if opened.content.is_none() {
            problem = problem.or(Some(Problem::NotBase64(Part::Content)));
        }
    }
    if count == SIGNED_PARTS {
        if token::decode(signature, cancel)?.is_none() {
            problem = problem.or(Some(Problem::NotBase64(Part::Signature)));
        }
        let unsigned = signature.is_empty() || has_no_algorithm(opened.header.as_deref(), cancel)?;
        opened.signature = Some(if unsigned {
            Signature::Unsigned
        } else {
            Signature::NotVerified
        });
    } else if !opened.is_encrypted {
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

/// RG-77 : `none`, quelles que soient les majuscules.
fn has_no_algorithm(header: Option<&str>, cancel: &Cancel) -> Result<bool, Cancelled> {
    let Some(header) = header else {
        return Ok(false);
    };
    if json::check(header, cancel)? != Checked::Object {
        return Ok(false);
    }
    let findings = json::inspect(header, &[ALGORITHM], cancel)?;
    let algorithm = findings.members.last();
    Ok(algorithm.is_some_and(|alg| json::unescape(&alg.value).eq_ignore_ascii_case("none")))
}

/// L'en-tête et le contenu viennent du token.
fn read(opened: Opened, cancel: &Cancel) -> Result<Report, Cancelled> {
    let mut report = Report {
        problem: opened.problem,
        signature: opened.signature,
        up_to_date: true,
        ..Report::default()
    };
    report.header = match opened.header {
        Some(text) => describe(text, true, &[], cancel)?,
        None => blank(),
    };
    report.content = blank();
    if opened.is_encrypted {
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

/// L'en-tête ou le contenu a été modifié : le token ne change pas (F-25, livraison 2).
fn compare(opened: &Opened, edited: Edited, cancel: &Cancel) -> Result<Report, Cancelled> {
    let same_header = opened.header.is_some()
        && is_same(
            opened.header.as_deref().unwrap_or_default(),
            &edited.header.text,
            cancel,
        )?;
    let same_content = match (&edited.content, &opened.content) {
        (None, _) => true,
        (Some(_), None) => false,
        (Some(edited), Some(bytes)) => match std::str::from_utf8(bytes) {
            Ok(text) => is_same(text, &edited.text, cancel)?,
            Err(_) => false,
        },
    };
    // Dans une page sans token, un champ vide n'est pas une erreur.
    let field = |edited: Text, wanted: &[&'static str]| {
        if opened.is_empty && edited.text.trim().is_empty() {
            return Ok(Field::default());
        }
        describe(edited.text, edited.format, wanted, cancel)
    };
    let header = field(edited.header, &[])?;
    let content = match edited.content {
        Some(content) => field(content, &CLAIMS)?,
        None => Field::default(),
    };
    Ok(Report {
        problem: opened.problem,
        signature: opened.signature,
        up_to_date: opened.is_empty || (same_header && same_content),
        header,
        content,
        // La page garde le sien : seul un token le change.
        kind: ContentKind::default(),
    })
}

/// RG-109 : la mise en forme ne compte pas.
fn is_same(original: &str, edited: &str, cancel: &Cancel) -> Result<bool, Cancelled> {
    if original == edited {
        return Ok(true);
    }
    for text in [original, edited] {
        if matches!(json::check(text, cancel)?, Checked::Invalid(_)) {
            return Ok(false);
        }
    }
    Ok(json::compact(original, cancel)? == json::compact(edited, cancel)?)
}

/// Contrôle un JSON, le met en forme si demandé, puis relève ses dates et ses doublons.
fn describe(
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
        dates: findings.members.into_iter().map(DateMark::from).collect(),
        text: format.then_some(text),
    })
}
