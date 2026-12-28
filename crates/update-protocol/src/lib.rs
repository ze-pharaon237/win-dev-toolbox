//! Ce que l'appli et `updater.exe` se disent (F-16, ADR 0013) : l'appli lance le programme avec une
//! action, il répond par une ligne de texte. Rien d'autre que les cas prévus ici n'est accepté.

use std::{fmt, str::FromStr};

#[cfg(test)]
#[path = "lib_test.rs"]
mod lib_test;

pub const APP_EXE: &str = "NgBlays-DevToolBox.exe";
pub const UPDATER_EXE: &str = "updater.exe";
/// Dans le dossier de l'appli : fichiers temporaires et travail en cours des outils (ADR 0016).
pub const CACHE: &str = ".cache";
/// Dans `.cache/` : le fichier téléchargé et la copie de l'ancienne version. Vidé au démarrage.
pub const UPDATE_FOLDER: &str = "update";

/// Les actions de `updater.exe`. « install » est suivi de l'empreinte du fichier.
pub const CHECK: &str = "check";
pub const DOWNLOAD: &str = "download";
pub const INSTALL: &str = "install";
/// RG-52 : donné à l'appli quand l'ancienne version a été remise en place.
pub const UPDATE_FAILED: &str = "--update-failed";

/// Un texte qui n'a pas la forme attendue.
#[derive(Debug, PartialEq, Eq)]
pub struct Unexpected;

/// ADR 0003 : une version au format `X.Y.Z`. L'ordre des champs donne l'ordre des versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

impl FromStr for Version {
    type Err = Unexpected;

    fn from_str(text: &str) -> Result<Self, Unexpected> {
        let mut parts = text.split('.').map(|part| part.parse().ok());
        let mut next = || parts.next().flatten().ok_or(Unexpected);
        let version = Self {
            major: next()?,
            minor: next()?,
            patch: next()?,
        };
        // Refuse « 1.2.3.4 », « 01.2.3 » ou « +1.2.3 » : une version n'a qu'une seule écriture.
        (version.to_string() == text)
            .then_some(version)
            .ok_or(Unexpected)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// RG-51 : l'empreinte SHA-256 d'un fichier, écrite en 64 chiffres hexadécimaux.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Digest(pub [u8; 32]);

impl FromStr for Digest {
    type Err = Unexpected;

    fn from_str(text: &str) -> Result<Self, Unexpected> {
        let text = text.as_bytes();
        if text.len() != 64 {
            return Err(Unexpected);
        }
        let value = |digit: u8| char::from(digit).to_digit(16).ok_or(Unexpected);
        let mut bytes = [0; 32];
        for (byte, [high, low]) in bytes.iter_mut().zip(text.as_chunks().0) {
            let number = value(*high)? * 16 + value(*low)?;
            *byte = u8::try_from(number).map_err(|_| Unexpected)?;
        }
        Ok(Self(bytes))
    }
}

impl fmt::Display for Digest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

/// Pourquoi une recherche ou un téléchargement n'a pas abouti.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// RG-54 : pas de réseau, ou GitHub bloqué.
    Network,
    /// GitHub a répondu par un refus, par exemple trop de demandes.
    Refused,
    /// RG-45, RG-51 : adresse, réponse ou empreinte inattendue.
    Invalid,
    /// Le fichier n'a pas pu être écrit.
    Disk,
    /// `updater.exe` est absent, bloqué ou n'a pas répondu.
    Unavailable,
}

impl Failure {
    const ALL: [(Self, &str); 5] = [
        (Self::Network, "network"),
        (Self::Refused, "refused"),
        (Self::Invalid, "invalid"),
        (Self::Disk, "disk"),
        (Self::Unavailable, "unavailable"),
    ];
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let known = Self::ALL.iter().find(|(failure, _)| failure == self);
        f.write_str(known.map_or("unknown", |(_, name)| name))
    }
}

impl FromStr for Failure {
    type Err = Unexpected;

    fn from_str(text: &str) -> Result<Self, Unexpected> {
        let known = Self::ALL.iter().find(|(_, name)| *name == text);
        known.map(|(failure, _)| *failure).ok_or(Unexpected)
    }
}

/// La réponse de `updater.exe`, sur une ligne.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    UpToDate,
    Available(Version),
    /// Le fichier est téléchargé et son empreinte est la bonne.
    Ready(Version, Digest),
    Failed(Failure),
}

impl fmt::Display for Reply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UpToDate => write!(f, "up-to-date"),
            Self::Available(version) => write!(f, "available {version}"),
            Self::Ready(version, digest) => write!(f, "ready {version} {digest}"),
            Self::Failed(failure) => write!(f, "failed {failure}"),
        }
    }
}

impl FromStr for Reply {
    type Err = Unexpected;

    fn from_str(text: &str) -> Result<Self, Unexpected> {
        let words: Vec<&str> = text.split_whitespace().collect();
        match words[..] {
            ["up-to-date"] => Ok(Self::UpToDate),
            ["available", version] => Ok(Self::Available(version.parse()?)),
            ["ready", version, digest] => Ok(Self::Ready(version.parse()?, digest.parse()?)),
            ["failed", failure] => Ok(Self::Failed(failure.parse()?)),
            _ => Err(Unexpected),
        }
    }
}
