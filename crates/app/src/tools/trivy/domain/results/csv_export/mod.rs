//! L'export CSV des vulnérabilités (F-56, RG-274, RG-275). Écrit sans bibliothèque.

use serde::{Deserialize, Serialize};

use super::{
    report::{Severity, Vulnerability},
    version::Ecosystem,
};

#[cfg(test)]
#[path = "csv_export_test.rs"]
mod csv_export_test;

/// Excel reconnaît ainsi l'UTF-8.
const BYTE_ORDER_MARK: &str = "\u{feff}";
const LINE_END: &str = "\r\n";

/// Dans l'ordre du fichier. Ces noms sont ceux de `settings.toml` : ils ne changent plus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Column {
    Id,
    Severity,
    Library,
    Installed,
    Proposed,
    Title,
    Link,
    FixedVersions,
    Status,
    Description,
    CvssScore,
    CvssVector,
    SeveritySource,
    Cwe,
    Published,
    Modified,
    Path,
    References,
}

impl Column {
    pub const ALL: [Self; 18] = [
        Self::Id,
        Self::Severity,
        Self::Library,
        Self::Installed,
        Self::Proposed,
        Self::Title,
        Self::Link,
        Self::FixedVersions,
        Self::Status,
        Self::Description,
        Self::CvssScore,
        Self::CvssVector,
        Self::SeveritySource,
        Self::Cwe,
        Self::Published,
        Self::Modified,
        Self::Path,
        Self::References,
    ];

    /// Celles qui sont cochées au départ.
    pub const DEFAULT: [Self; 7] = [
        Self::Id,
        Self::Severity,
        Self::Library,
        Self::Installed,
        Self::Proposed,
        Self::Title,
        Self::Link,
    ];
}

/// RG-308
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Separator {
    #[default]
    Semicolon,
    Comma,
}

impl Separator {
    fn letter(self) -> char {
        match self {
            Self::Semicolon => ';',
            Self::Comma => ',',
        }
    }
}

/// Les noms affichés dans le fichier, dans la langue de l'appli.
pub struct Names<'a> {
    pub column: &'a dyn Fn(Column) -> &'a str,
    pub severity: &'a dyn Fn(Severity) -> &'a str,
}

/// Une ligne de titres, puis une par vulnérabilité, dans l'ordre reçu. L'ordre des colonnes est toujours
/// celui de `Column::ALL`.
pub fn write<'a>(
    found: impl IntoIterator<Item = &'a Vulnerability>,
    ecosystem: Ecosystem,
    chosen: &[Column],
    separator: Separator,
    names: &Names<'_>,
) -> String {
    let columns = Column::ALL.into_iter();
    let columns: Vec<Column> = columns.filter(|column| chosen.contains(column)).collect();
    let mut text = BYTE_ORDER_MARK.to_owned();
    let mut add_line = |cells: &mut dyn Iterator<Item = String>| {
        for (index, cell) in cells.enumerate() {
            if index > 0 {
                text.push(separator.letter());
            }
            text.push_str(&escaped(cell, separator));
        }
        text.push_str(LINE_END);
    };
    add_line(
        &mut columns
            .iter()
            .map(|&column| (names.column)(column).to_owned()),
    );
    for one in found {
        let value = |&column: &Column| match column {
            Column::Severity => (names.severity)(one.severity).to_owned(),
            Column::Proposed => one.proposed(ecosystem).unwrap_or_default(),
            other => plain_value(one, other),
        };
        add_line(&mut columns.iter().map(value));
    }
    text
}

/// Ce que Trivy a écrit, tel quel.
fn plain_value(one: &Vulnerability, column: Column) -> String {
    let cvss = one.cvss();
    match column {
        Column::Id => one.id.clone(),
        Column::Library => one.library.clone(),
        Column::Installed => one.installed.clone(),
        Column::Title => one.title.clone(),
        Column::Link => one.link.clone(),
        Column::FixedVersions => one.fixed.clone(),
        Column::Status => one.status.clone(),
        Column::Description => one.description.clone(),
        Column::CvssScore => cvss.map_or(String::new(), |(score, _)| score.to_string()),
        Column::CvssVector => cvss.map_or(String::new(), |(_, vector)| vector.to_owned()),
        Column::SeveritySource => one.severity_source.clone(),
        Column::Cwe => one.cwe.join(", "),
        Column::Published => day(&one.published),
        Column::Modified => day(&one.modified),
        Column::Path => one.path.clone(),
        Column::References => one.references.join(", "),
        // Calculées, ou traduites, par `write`.
        Column::Severity | Column::Proposed => String::new(),
    }
}

/// Le jour, au format ISO : « 2020-07-15T17:15:11.797Z » donne « 2020-07-15 ».
fn day(date: &str) -> String {
    date.split('T').next().unwrap_or_default().to_owned()
}

/// RG-275 : une formule est neutralisée, puis la valeur est mise entre guillemets si elle en a besoin.
fn escaped(mut cell: String, separator: Separator) -> String {
    if cell.starts_with(['=', '+', '-', '@']) {
        cell.insert(0, '\'');
    }
    if cell.contains([separator.letter(), '"', '\r', '\n']) {
        cell = format!("\"{}\"", cell.replace('"', "\"\""));
    }
    cell
}
