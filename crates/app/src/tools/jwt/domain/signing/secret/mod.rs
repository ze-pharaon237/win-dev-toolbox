//! Le secret d'un algorithme `HS…` : le lire et le contrôler (RG-81, RG-83, RG-87). La clé PEM, gardée
//! à côté, est lue par `key.rs`.
//! Sans egui (RG-19).

use base64::{
    Engine as _, alphabet,
    engine::{
        DecodePaddingMode,
        general_purpose::{GeneralPurpose, GeneralPurposeConfig},
    },
};

use serde::{Deserialize, Serialize};

use super::algorithm::Algorithm;

#[cfg(test)]
#[path = "secret_test.rs"]
mod secret_test;

/// Avec ou sans « = » à la fin.
const BASE64: GeneralPurpose = GeneralPurpose::new(
    &alphabet::STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_allow_trailing_bits(true)
        .with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

/// Le début d'une clé ou d'un certificat au format PEM.
const PEM: &str = "-----BEGIN ";

/// RG-83
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Encoding {
    #[default]
    Text,
    Base64,
}

/// Le secret et la clé PEM tels qu'ils sont saisis. RG-112 : chacun a sa place. Sans `Debug` : ils ne
/// doivent s'afficher nulle part par erreur.
/// RG-28 : le JWT déclare ces champs, gardés selon leur réglage (RG-123).
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Secret {
    pub text: String,
    pub encoding: Encoding,
    /// RG-84
    pub key: String,
}

/// Pourquoi un secret ne peut pas servir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecretProblem {
    NotBase64,
    /// RG-81 : une clé collée comme secret. L'accepter est une faille connue des bibliothèques JWT.
    IsKey,
}

/// Ce qu'il faut dire du secret, sans jamais le citer (RG-15).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SecretNotes {
    pub problem: Option<SecretProblem>,
    /// RG-87 : plus court que la norme. Sa taille, puis celle demandée, en octets.
    pub too_short: Option<(usize, usize)>,
    /// RG-83 : un espace au début ou à la fin.
    pub has_outer_space: bool,
}

impl Secret {
    /// Faux s'il n'y a ni secret, ni clé à perdre (RG-140).
    pub fn is_blank(&self) -> bool {
        self.text.is_empty() && self.key.is_empty()
    }

    /// RG-83 : les retours à la ligne au début et à la fin ne comptent pas.
    fn trimmed(&self) -> &str {
        self.text.trim_matches(['\r', '\n'])
    }

    /// Les octets du secret, ou `None` si rien n'est saisi.
    pub fn read(&self) -> Result<Option<Vec<u8>>, SecretProblem> {
        let text = self.trimmed();
        if text.contains(PEM) {
            return Err(SecretProblem::IsKey);
        }
        let bytes = match self.encoding {
            Encoding::Text => text.as_bytes().to_vec(),
            Encoding::Base64 => decode(text).ok_or(SecretProblem::NotBase64)?,
        };
        // La même clé, encodée une fois de plus.
        if bytes.windows(PEM.len()).any(|part| part == PEM.as_bytes()) {
            return Err(SecretProblem::IsKey);
        }
        Ok((!bytes.is_empty()).then_some(bytes))
    }

    pub fn notes(&self, algorithm: Algorithm) -> SecretNotes {
        let text = self.trimmed();
        let has_outer_space = self.encoding == Encoding::Text
            && (text.starts_with(char::is_whitespace) || text.ends_with(char::is_whitespace));
        let (problem, size) = match self.read() {
            Ok(bytes) => (None, bytes.map(|bytes| bytes.len())),
            Err(problem) => (Some(problem), None),
        };
        let minimum = algorithm.minimum_secret();
        SecretNotes {
            problem,
            too_short: size
                .filter(|size| *size < minimum)
                .map(|size| (size, minimum)),
            has_outer_space,
        }
    }
}

/// Les deux écritures du Base64 sont acceptées : « +/ » et « -_ ».
fn decode(text: &str) -> Option<Vec<u8>> {
    let text: String = text
        .chars()
        .filter(|letter| !letter.is_whitespace())
        .map(|letter| match letter {
            '-' => '+',
            '_' => '/',
            other => other,
        })
        .collect();
    BASE64.decode(text).ok()
}
