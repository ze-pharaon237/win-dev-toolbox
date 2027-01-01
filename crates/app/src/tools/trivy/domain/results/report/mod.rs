//! Lit la réponse de Trivy (RG-255, RG-269, RG-283). Les textes du rapport sont en anglais.

use std::{
    collections::{BTreeMap, BTreeSet, HashSet},
    fs::File,
    io::{self, BufReader},
    path::Path,
};

use serde::{Deserialize, Serialize};
use serde_json::Number;

use super::version::{self, Ecosystem};
use crate::tools::trivy::domain::files::skipped_part::SkippedPart;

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
    #[serde(rename = "Description", default)]
    pub description: String,
    /// RG-273 : l'adresse de sa fiche.
    #[serde(rename = "PrimaryURL", default)]
    pub link: String,
    #[serde(rename = "Status", default)]
    pub status: String,
    /// D'où vient sa gravité, par exemple « ghsa ».
    #[serde(rename = "SeveritySource", default)]
    pub severity_source: String,
    #[serde(rename = "DataSource", default)]
    pub(super) source: DataSource,
    #[serde(rename = "CVSS", default)]
    pub(super) cvss: BTreeMap<String, Cvss>,
    #[serde(rename = "CweIDs", default)]
    pub cwe: Vec<String>,
    /// Au format ISO, avec l'heure.
    #[serde(rename = "PublishedDate", default)]
    pub published: String,
    #[serde(rename = "LastModifiedDate", default)]
    pub modified: String,
    /// Dans un `.jar`, la place de la bibliothèque.
    #[serde(rename = "PkgPath", default)]
    pub path: String,
    #[serde(rename = "References", default)]
    pub references: Vec<String>,
}

/// La base qui décrit la vulnérabilité.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub(super) struct DataSource {
    #[serde(rename = "Name", default)]
    name: String,
}

/// Un score par organisme. `Number` garde le nombre tel qu'il est écrit.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(super) struct Cvss {
    #[serde(rename = "V3Score")]
    score: Option<Number>,
    #[serde(rename = "V3Vector", default)]
    vector: String,
}

impl Vulnerability {
    /// Presque vide, pour les tests.
    #[cfg(test)]
    pub fn new(id: &str, severity: Severity) -> Self {
        let text = format!("{{\"VulnerabilityID\":\"{id}\"}}");
        let empty: Self = serde_json::from_str(&text).expect("valid");
        Self { severity, ..empty }
    }

    pub fn source(&self) -> &str {
        &self.source.name
    }

    /// RG-271 : la version à installer pour elle seule.
    pub fn proposed(&self, ecosystem: Ecosystem) -> Option<String> {
        version::proposed(ecosystem, &self.installed, &self.fixed)
    }

    /// Le score et le vecteur CVSS v3 : de l'organisme qui a donné la gravité, sinon du NVD, sinon du
    /// premier qui en a un.
    pub fn cvss(&self) -> Option<(&Number, &str)> {
        let preferred = [&*self.severity_source, "nvd"];
        let preferred = preferred.iter().filter_map(|name| self.cvss.get(*name));
        preferred
            .chain(self.cvss.values())
            .find_map(|cvss| Some((cvss.score.as_ref()?, &*cvss.vector)))
    }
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
    /// « direct », « indirect »…
    #[serde(default)]
    relationship: String,
}

impl Library {
    /// RG-641 : le projet scanné, ou l'un de ses modules. Sa version n'apprend rien.
    fn is_project(&self) -> bool {
        matches!(&*self.relationship, "root" | "workspace")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// RG-255 : faux si Trivy a répondu sans avoir rien analysé.
    pub is_analyzed: bool,
    /// De la plus grave à la moins grave, puis par bibliothèque.
    pub vulnerabilities: Vec<Vulnerability>,
    /// RG-283 : le nombre de bibliothèques sans version, ou dont les dépendances sont inconnues.
    pub incomplete: usize,
    /// RG-639, RG-640, RG-648 : ce que Trivy a sauté dans le fichier.
    pub skipped: Option<SkippedPart>,
}

impl Report {
    /// RG-639 : un fichier dont toutes les lignes sont sautées n'est ni vide, ni abîmé.
    pub fn with_skipped(mut self, skipped: Option<SkippedPart>) -> Self {
        self.is_analyzed |= skipped.is_some_and(|part| part.libraries > 0);
        self.skipped = skipped;
        self
    }

    pub fn summary(&self) -> Summary {
        let mut summary = Summary {
            is_analyzed: self.is_analyzed,
            incomplete: self.incomplete,
            skipped: self.skipped,
            ..Summary::default()
        };
        for found in &self.vulnerabilities {
            summary.counts[found.severity as usize] += 1;
            summary.fixable += usize::from(version::is_fixable(&found.fixed));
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
    /// Absent d'une liste gardée par la 0.36.0.
    #[serde(default)]
    pub skipped: Option<SkippedPart>,
}

impl Summary {
    /// RG-283, RG-639 : il peut manquer des vulnérabilités.
    pub fn is_incomplete(&self) -> bool {
        self.incomplete > 0 || self.skipped.is_some()
    }

    /// Le nombre de bibliothèques mal ou pas analysées. 0 si rien ne permet de le savoir.
    pub fn missing(&self) -> usize {
        self.incomplete + self.skipped.map_or(0, |part| part.libraries)
    }

    pub fn count(&self, severity: Severity) -> usize {
        self.counts[severity as usize]
    }

    pub fn total(&self) -> usize {
        self.counts.iter().sum()
    }
}

/// `not_found` : les bibliothèques signalées par `missing_library`.
pub fn read(path: &Path, ecosystem: Ecosystem, not_found: BTreeSet<String>) -> io::Result<Report> {
    let file = BufReader::new(File::open(path)?);
    let document: Document = serde_json::from_reader(file)?;
    Ok(sort_out(document, ecosystem, not_found))
}

fn sort_out(document: Document, ecosystem: Ecosystem, mut incomplete: BTreeSet<String>) -> Report {
    let mut is_analyzed = false;
    let mut vulnerabilities = Vec::new();
    // RG-269 : même identifiant, même bibliothèque, même version.
    let mut seen = HashSet::new();
    for result in document.results {
        is_analyzed |= !result.packages.is_empty() || !result.vulnerabilities.is_empty();
        for library in result.packages {
            let is_known = !library.version.is_empty() && ecosystem.can_compare(&library.version);
            if !is_known && !library.is_project() {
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
        skipped: None,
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
