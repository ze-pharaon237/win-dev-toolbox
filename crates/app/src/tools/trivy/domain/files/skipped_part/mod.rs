//! Ce que Trivy saute dans un fichier sans le dire (RG-639, RG-640, RG-648). Son rapport ne permet pas de
//! le voir : l'appli regarde elle-même dans la copie.

use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::accepted_file::FileKind;
use crate::tools::trivy::domain::results::python_version;

#[cfg(test)]
#[path = "skipped_part_test.rs"]
mod skipped_part_test;

/// Ces noms sont ceux de la liste gardée (RG-277) : ils ne changent plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkipReason {
    /// RG-639 : `requirements.txt`, les versions qui ne sont pas exactes.
    InexactVersions,
    /// RG-640 : `go.mod` d'avant Go 1.17, les dépendances indirectes.
    OldGoMod,
    /// RG-640 : `pnpm-lock.yaml` d'avant la version 9, celles de développement.
    OldPnpmLock,
    /// RG-648 : `Pipfile.lock`, celles de développement.
    PipfileDevelop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedPart {
    pub reason: SkipReason,
    /// Le nombre de bibliothèques sautées, ou 0 si rien ne permet de le savoir.
    pub libraries: usize,
}

/// `wants_dev` : je veux aussi les dépendances de développement (RG-638).
pub fn find(file: &Path, kind: FileKind, wants_dev: bool) -> io::Result<Option<SkippedPart>> {
    let is_concerned = match kind {
        FileKind::Requirements | FileKind::GoMod => true,
        FileKind::PnpmLock | FileKind::PipfileLock => wants_dev,
        _ => false,
    };
    if !is_concerned {
        return Ok(None);
    }
    Ok(look_in(&decoded(&fs::read(file)?), kind))
}

fn look_in(text: &str, kind: FileKind) -> Option<SkippedPart> {
    let counted = |reason, libraries| (libraries > 0).then_some(SkippedPart { reason, libraries });
    let old = |reason, is_old: bool| {
        is_old.then_some(SkippedPart {
            reason,
            libraries: 0,
        })
    };
    match kind {
        FileKind::Requirements => {
            let skipped = text.lines().filter(|line| is_skipped_requirement(line));
            counted(SkipReason::InexactVersions, skipped.count())
        }
        FileKind::GoMod => old(SkipReason::OldGoMod, is_before_go_1_17(text)),
        FileKind::PnpmLock => old(SkipReason::OldPnpmLock, is_before_pnpm_9(text)),
        FileKind::PipfileLock => {
            let file: Value = serde_json::from_str(text).ok()?;
            let develop = file.get("develop").and_then(Value::as_object);
            counted(
                SkipReason::PipfileDevelop,
                develop.map_or(0, |all| all.len()),
            )
        }
        _ => None,
    }
}

/// Un `requirements.txt` écrit par PowerShell est souvent en UTF-16. Trivy le lit aussi.
fn decoded(bytes: &[u8]) -> String {
    let wide = |bytes: &[u8], read: fn([u8; 2]) -> u16| {
        let (pairs, _) = bytes.as_chunks::<2>();
        let units: Vec<u16> = pairs.iter().map(|pair| read(*pair)).collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xFF, 0xFE, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xFE, 0xFF, rest @ ..] => wide(rest, u16::from_be_bytes),
        [0xEF, 0xBB, 0xBF, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        _ => String::from_utf8_lossy(bytes).into_owned(),
    }
}

/// RG-639 : une bibliothèque que Trivy ne retient pas. Il lit chaque ligne seule, comme ici, et n'accepte
/// que « nom==version ».
fn is_skipped_requirement(line: &str) -> bool {
    let line = line.trim();
    // Ces options amènent d'autres bibliothèques, que Trivy ne cherche pas.
    let adds_libraries = ["-r", "-e", "--requirement", "--editable"];
    if adds_libraries.iter().any(|option| line.starts_with(option)) {
        return true;
    }
    let line = line.replace([' ', '\t', '\\'], "");
    let line = ["#", ";", "--"]
        .iter()
        .fold(&*line, |line, end| line.split(*end).next().unwrap_or(line));
    // « [crypto] », entre le nom et la version.
    let line = match (line.split_once('['), line.split_once(']')) {
        (Some((before, _)), Some((_, after))) => format!("{before}{after}"),
        _ => line.to_owned(),
    };
    let is_name = |letter: char| letter.is_alphanumeric() || "._-".contains(letter);
    let (name, versions) =
        line.split_at(line.find(|letter| !is_name(letter)).unwrap_or(line.len()));
    // Vide, la suite de la ligne d'avant, ou une option comme « -c » ou « -i ».
    if name.is_empty() || name.starts_with('-') {
        return false;
    }
    let mut versions = versions.split(',');
    let exact = versions.find_map(|version| version.strip_prefix("=="));
    !exact.is_some_and(python_version::is_valid)
}

/// RG-640 : sans ligne « go », c'est Go 1.16.
fn is_before_go_1_17(text: &str) -> bool {
    let version = text.lines().find_map(|line| {
        let mut words = line.split_whitespace();
        (words.next() == Some("go")).then(|| words.next()).flatten()
    });
    let mut numbers = version.unwrap_or("1.16").split(['.', 'r', 'b']);
    let mut number = || numbers.next().and_then(|number| number.parse().ok());
    (number().unwrap_or(1), number().unwrap_or(0)) < (1_u32, 17_u32)
}

/// RG-640 : « lockfileVersion: '6.0' ». Depuis pnpm 11, le fichier peut en contenir deux.
fn is_before_pnpm_9(text: &str) -> bool {
    let versions = text
        .lines()
        .filter_map(|line| line.strip_prefix("lockfileVersion:"));
    let mut majors = versions.filter_map(|version| {
        let version = version.trim().trim_matches(['\'', '"']);
        version.split('.').next()?.parse::<u32>().ok()
    });
    majors.any(|major| major < 9)
}
