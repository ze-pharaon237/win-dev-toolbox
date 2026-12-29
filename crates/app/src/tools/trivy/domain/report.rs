//! Lit la réponse de Trivy (RG-255, RG-269, RG-283). Les textes du rapport sont en anglais.

use std::{
    collections::{BTreeSet, HashSet},
    fs::File,
    io::{self, BufReader},
    path::Path,
};

use serde::{Deserialize, Serialize};

#[cfg(test)]
#[path = "report_test.rs"]
mod report_test;

/// De la plus grave à la moins grave : l'ordre sert au tri.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    /// Aussi pour une gravité que l'outil ne connaît pas.
    #[serde(other)]
    Unknown,
}

impl Severity {
    pub const FROM_WORST: [Self; 5] = [
        Self::Critical,
        Self::High,
        Self::Medium,
        Self::Low,
        Self::Unknown,
    ];
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Vulnerability {
    #[serde(rename = "VulnerabilityID")]
    pub id: String,
    #[serde(rename = "PkgName", default)]
    pub library: String,
    #[serde(rename = "InstalledVersion", default)]
    pub installed: String,
    /// Une ou plusieurs versions, ou rien.
    #[serde(rename = "FixedVersion", default)]
    pub fixed: String,
    #[serde(rename = "Severity", default = "unknown")]
    pub severity: Severity,
    #[serde(rename = "Title", default)]
    pub title: String,
}

fn unknown() -> Severity {
    Severity::Unknown
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Document {
    #[serde(default)]
    results: Vec<Analyzed>,
}

/// Trivy ne décrit que les fichiers qu'il a su lire.
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Analyzed {
    #[serde(default)]
    packages: Vec<Library>,
    #[serde(default)]
    vulnerabilities: Vec<Vulnerability>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Library {
    #[serde(default)]
    name: String,
    /// Absente si Trivy ne l'a pas trouvée.
    #[serde(default)]
    version: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// RG-255 : faux si Trivy a répondu sans avoir rien analysé.
    pub is_analyzed: bool,
    /// De la plus grave à la moins grave, puis par bibliothèque.
    pub vulnerabilities: Vec<Vulnerability>,
    /// RG-283 : le nombre de bibliothèques sans version, ou dont les dépendances sont inconnues.
    pub incomplete: usize,
}

impl Report {
    pub fn summary(&self) -> Summary {
        let mut summary = Summary {
            is_analyzed: self.is_analyzed,
            incomplete: self.incomplete,
            ..Summary::default()
        };
        for found in &self.vulnerabilities {
            summary.counts[found.severity as usize] += 1;
            summary.fixable += usize::from(!found.fixed.is_empty());
        }
        summary
    }
}

/// RG-263 : ce que la liste montre d'un résultat, sans le relire.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    pub is_analyzed: bool,
    /// Dans l'ordre de `Severity::FROM_WORST`.
    counts: [usize; Severity::FROM_WORST.len()],
    /// Les vulnérabilités qui ont une version corrigée.
    pub fixable: usize,
    pub incomplete: usize,
}

impl Summary {
    pub fn count(&self, severity: Severity) -> usize {
        self.counts[severity as usize]
    }

    pub fn total(&self) -> usize {
        self.counts.iter().sum()
    }
}

/// `not_found` : les bibliothèques signalées par `missing_library`.
pub fn read(path: &Path, not_found: BTreeSet<String>) -> io::Result<Report> {
    let file = BufReader::new(File::open(path)?);
    let document: Document = serde_json::from_reader(file)?;
    Ok(sort_out(document, not_found))
}

fn sort_out(document: Document, mut incomplete: BTreeSet<String>) -> Report {
    let mut is_analyzed = false;
    let mut vulnerabilities = Vec::new();
    // RG-269 : même identifiant, même bibliothèque, même version.
    let mut seen = HashSet::new();
    for result in document.results {
        is_analyzed |= !result.packages.is_empty() || !result.vulnerabilities.is_empty();
        for library in result.packages {
            if library.version.is_empty() {
                incomplete.insert(library.name);
            }
        }
        for found in result.vulnerabilities {
            let key = (
                found.id.clone(),
                found.library.clone(),
                found.installed.clone(),
            );
            if seen.insert(key) {
                vulnerabilities.push(found);
            }
        }
    }
    vulnerabilities.sort_by(|a, b| {
        let by_severity = a.severity.cmp(&b.severity);
        by_severity
            .then_with(|| a.library.cmp(&b.library))
            .then_with(|| a.id.cmp(&b.id))
    });
    Report {
        is_analyzed,
        vulnerabilities,
        incomplete: incomplete.len(),
    }
}

/// RG-283 : un dépôt Maven inaccessible, ou une bibliothèque qui n'y est pas, ne se voit que dans les
/// messages. Rend le nom de la bibliothèque, sans sa version.
pub fn missing_library(message: &str) -> Option<&str> {
    let (before, _) = message.split_once(" was not found in local/remote repositories")?;
    let start = before.rfind(|char: char| char.is_whitespace() || char == '"');
    let artifact = &before[start.map_or(0, |place| place + 1)..];
    Some(artifact.rsplit_once(':').map_or(artifact, |(name, _)| name))
}
