//! Comparer des versions et choisir celle à installer (RG-271, RG-311).

use std::{cmp::Ordering, iter::Peekable, str::Chars};

use self::fixed_version::{FixedVersion, listed};
use super::{cocoapods_version, python_version};
use crate::tools::trivy::domain::files::accepted_file::FileKind;

mod fixed_version;

pub use self::fixed_version::is_fixable;

#[cfg(test)]
#[path = "version_test.rs"]
mod version_test;

/// RG-642 : les familles de versions. Elles ne classent pas « 1.0-jre » et « 1.0 » de la même façon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ecosystem {
    /// Les règles de semver : Node.js, Go, Rust, PHP, Dart, Julia, et Swift sans CocoaPods.
    Npm,
    Java,
    Python,
    CocoaPods,
}

impl Ecosystem {
    pub fn of(kind: FileKind) -> Self {
        match kind {
            FileKind::GradleLock | FileKind::Pom | FileKind::Jar => Self::Java,
            FileKind::Requirements
            | FileKind::PipfileLock
            | FileKind::PoetryLock
            | FileKind::UvLock
            | FileKind::Pylock => Self::Python,
            FileKind::PodfileLock => Self::CocoaPods,
            FileKind::PackageLock
            | FileKind::YarnLock
            | FileKind::PnpmLock
            | FileKind::BunLock
            | FileKind::GoMod
            | FileKind::CargoLock
            | FileKind::ComposerLock
            | FileKind::PubspecLock
            | FileKind::PackageResolved
            | FileKind::JuliaManifest => Self::Npm,
        }
    }

    pub fn compare(self, a: &str, b: &str) -> Ordering {
        match self {
            Self::Npm => compare_npm(a, b),
            Self::Java => compare_java(a, b),
            Self::Python => python_version::compare(a, b),
            Self::CocoaPods => cocoapods_version::compare(a, b),
        }
    }

    /// RG-647 : Trivy ne sait pas comparer le nom d'une branche, et ne le dit pas. En Java, une vraie
    /// version peut commencer par une lettre, comme « Finchley.SR1 ».
    pub fn can_compare(self, version: &str) -> bool {
        let version = version.trim_start_matches(['v', 'V', '=']);
        self == Self::Java || version.starts_with(|letter: char| letter.is_ascii_digit())
    }
}

/// Un morceau de version : « 2.0-rc1 » en a quatre, 2, 0, « rc » et 1.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Part {
    /// Sans ses zéros de tête, en texte : une date comme 20201212 ou plus long encore ne déborde pas.
    Number(String),
    Word(String),
}

impl Part {
    fn is_zero(&self) -> bool {
        *self == Self::Number(String::new())
    }

    /// La place d'un mot, comme dans Maven. Une version sans mot vaut 0.
    fn rank(word: &str) -> i8 {
        match word {
            "alpha" | "a" => -5,
            "beta" | "b" => -4,
            "milestone" | "m" => -3,
            "rc" | "cr" => -2,
            "snapshot" => -1,
            "sp" => 1,
            _ => 2,
        }
    }

    /// Une version plus courte s'arrête ici : « 1.0-rc1 » est avant « 1.0 », et « 1.0.1 » après.
    fn against_nothing(&self) -> Ordering {
        match self {
            Self::Number(number) if number.is_empty() => Ordering::Equal,
            Self::Number(_) => Ordering::Greater,
            Self::Word(word) => Self::rank(word).cmp(&0),
        }
    }
}

impl Ord for Part {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Number(a), Self::Number(b)) => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
            (Self::Number(_), Self::Word(_)) => Ordering::Greater,
            (Self::Word(_), Self::Number(_)) => Ordering::Less,
            (Self::Word(a), Self::Word(b)) => {
                Self::rank(a).cmp(&Self::rank(b)).then_with(|| a.cmp(b))
            }
        }
    }
}

impl PartialOrd for Part {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn take_while(letters: &mut Peekable<Chars<'_>>, is_kept: impl Fn(char) -> bool) -> String {
    let mut taken = String::new();
    while let Some(letter) = letters.next_if(|letter| is_kept(*letter)) {
        taken.push(letter);
    }
    taken
}

fn parts(version: &str) -> Vec<Part> {
    let version = version.trim().trim_start_matches(['v', 'V', '=']);
    let mut letters = version.chars().peekable();
    let mut parts = Vec::new();
    while let Some(&letter) = letters.peek() {
        let part = if letter.is_ascii_digit() {
            let number = take_while(&mut letters, |letter| letter.is_ascii_digit());
            Part::Number(number.trim_start_matches('0').to_owned())
        } else if letter.is_alphabetic() {
            let word = take_while(&mut letters, char::is_alphabetic).to_lowercase();
            // « 1.0.RELEASE » est la même version que « 1.0 ».
            if matches!(&*word, "release" | "final" | "ga") {
                continue;
            }
            Part::Word(word)
        } else {
            letters.next();
            continue;
        };
        // « 1.0.0-rc1 » et « 1.0-rc1 » sont la même version.
        if matches!(part, Part::Word(_)) {
            drop_zeros(&mut parts);
        }
        parts.push(part);
    }
    drop_zeros(&mut parts);
    parts
}

fn drop_zeros(parts: &mut Vec<Part>) {
    while parts.last().is_some_and(Part::is_zero) {
        parts.pop();
    }
}

fn compare_java(a: &str, b: &str) -> Ordering {
    let (a, b) = (parts(a), parts(b));
    let length = a.len().max(b.len());
    (0..length)
        .map(|index| match (a.get(index), b.get(index)) {
            (Some(a), Some(b)) => a.cmp(b),
            (Some(a), None) => a.against_nothing(),
            (None, Some(b)) => b.against_nothing().reverse(),
            (None, None) => Ordering::Equal,
        })
        .find(|order| order.is_ne())
        .unwrap_or(Ordering::Equal)
}

/// Les règles de semver : tout ce qui suit un tiret est avant la version, et « + » ne compte pas.
fn compare_npm(a: &str, b: &str) -> Ordering {
    let split = |version: &str| {
        let version = version.split('+').next().unwrap_or_default().to_owned();
        match version.split_once('-') {
            Some((core, before)) => (core.to_owned(), Some(before.to_owned())),
            None => (version, None),
        }
    };
    let ((core_a, before_a), (core_b, before_b)) = (split(a), split(b));
    compare_java(&core_a, &core_b).then_with(|| match (before_a, before_b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => a.split('.').map(npm_part).cmp(b.split('.').map(npm_part)),
    })
}

/// Un nombre passe avant un mot.
fn npm_part(text: &str) -> (bool, Number) {
    if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) {
        (false, number(text))
    } else {
        (true, (0, text.to_owned()))
    }
}

/// Les nombres se comparent par leur longueur, puis chiffre à chiffre : aucun n'est trop long.
pub(super) type Number = (usize, String);

pub(super) fn number(digits: &str) -> Number {
    let digits = digits.trim_start_matches('0');
    (digits.len(), digits.to_owned())
}

/// RG-271 : la plus petite version corrigée supérieure à celle installée.
pub fn proposed(ecosystem: Ecosystem, installed: &str, fixed: &str) -> Option<String> {
    listed(fixed)
        .filter(|version| version.against(ecosystem, installed).is_gt())
        .min_by(|a, b| a.compare(ecosystem, *b))
        .map(FixedVersion::text)
}

/// RG-271, RG-311 : la plus petite version qui corrige à coup sûr toutes les vulnérabilités corrigeables.
/// `fixed` : les versions corrigées de chacune, telles que Trivy les écrit.
pub fn proposed_for_all(ecosystem: Ecosystem, installed: &str, fixed: &[&str]) -> Option<String> {
    let is_higher = |version: &FixedVersion<'_>| version.against(ecosystem, installed).is_gt();
    let fixable: Vec<Vec<FixedVersion<'_>>> = fixed
        .iter()
        .map(|fixed| listed(fixed).filter(is_higher).collect())
        .filter(|versions: &Vec<_>| !versions.is_empty())
        .collect();
    let mut candidates: Vec<FixedVersion<'_>> = fixable.iter().flatten().copied().collect();
    candidates.sort_by(|a, b| a.compare(ecosystem, *b));
    candidates.dedup();
    // La plus grande de toutes convient toujours : il y a une réponse dès qu'il y a un correctif.
    let is_enough = |candidate: &FixedVersion<'_>| {
        let mut fixable = fixable.iter();
        fixable.all(|versions| is_fixed_by(ecosystem, *candidate, versions))
    };
    let found = candidates.into_iter().find(is_enough);
    found.map(FixedVersion::text)
}

/// Au-delà de la dernière version corrigée, toujours. Entre deux, seulement dans la même branche :
/// avec « 2.12.2, 2.15.0 », 2.12.4 est corrigée, mais 2.13.0 ne l'est peut-être pas.
fn is_fixed_by(
    ecosystem: Ecosystem,
    candidate: FixedVersion<'_>,
    versions: &[FixedVersion<'_>],
) -> bool {
    let reached = |version: &&FixedVersion<'_>| candidate.compare(ecosystem, **version).is_ge();
    versions.iter().all(|version| reached(&version))
        || versions
            .iter()
            .filter(reached)
            .any(|version| branch(version.version) == branch(candidate.version))
}

/// Les deux premiers nombres : la branche de « 2.12.4 » est 2.12.
fn branch(version: &str) -> [Part; 2] {
    let mut parts = parts(version).into_iter();
    [(); 2].map(|()| match parts.next() {
        Some(number @ Part::Number(_)) => number,
        _ => Part::Number(String::new()),
    })
}
