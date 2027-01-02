//! Ce que l'outil demande à Trivy, et ce qu'il lui laisse voir du PC (RG-257 à RG-260).

use std::{
    ffi::{OsStr, OsString},
    path::Path,
};

use crate::tools::trivy::domain::{
    bases::{Base, Folders},
    files::accepted_file::FileKind,
};

#[cfg(test)]
#[path = "command_test.rs"]
mod command_test;

/// Les seules variables transmises : celles dont Windows a besoin, et le proxy (RG-260).
const KEPT_VARIABLES: [&str; 6] = [
    "SYSTEMROOT",
    "SYSTEMDRIVE",
    "WINDIR",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "NO_PROXY",
];

#[derive(Clone, Copy, Debug)]
pub enum Step<'a> {
    Download(Base),
    Scan {
        file: &'a Path,
        kind: FileKind,
        report: &'a Path,
        /// RG-285 : seulement pour un `pom.xml`, avec mon accord.
        uses_maven: bool,
        dev_dependencies: bool,
    },
}

pub fn arguments(step: Step<'_>, folders: &Folders) -> Vec<OsString> {
    // Un `.jar` n'est pas analysé par « fs ».
    let action = match step {
        Step::Download(Base::Java)
        | Step::Scan {
            kind: FileKind::Jar,
            ..
        } => "rootfs",
        _ => "fs",
    };
    let mut arguments: Vec<OsString> = vec![action.into(), "--cache-dir".into()];
    arguments.push(folders.cache.clone().into());
    let mut add = |texts: &[&str]| arguments.extend(texts.iter().map(OsString::from));
    // RG-259 : ni télémétrie, ni recherche de version. RG-260 : aucun fichier de réglages.
    add(&["--disable-telemetry", "--skip-version-check"]);
    add(&["--config=", "--ignorefile="]);
    // Sans cela, un téléchargement de plus de cinq minutes serait coupé.
    add(&["--timeout", "24h"]);
    match step {
        Step::Download(base) => {
            add(&[match base {
                Base::Vulnerabilities => "--download-db-only",
                Base::Java => "--download-java-db-only",
            }]);
            // Trivy veut un dossier, même s'il ne le regarde pas.
            arguments.push(folders.scan.clone().into());
        }
        Step::Scan {
            file,
            kind,
            report,
            uses_maven,
            dev_dependencies,
        } => {
            add(&["--scanners", "vuln", "--format", "json"]);
            // RG-254 : les bases sont déjà prêtes.
            add(&["--skip-db-update", "--skip-java-db-update"]);
            // RG-255, RG-283 : un fichier abîmé ou un dépôt inaccessible ne se voit qu'ainsi.
            add(&["--debug"]);
            if !(uses_maven && kind == FileKind::Pom) {
                add(&["--offline-scan"]);
            }
            // Sans cela, Trivy écarte les bibliothèques de développement et de test.
            if dev_dependencies {
                add(&["--include-dev-deps"]);
            }
            add(&["--output"]);
            arguments.push(report.into());
            arguments.push(match (kind, file.parent()) {
                // RG-649 : Trivy doit voir aussi le `Project.toml`. Le dossier ne contient que les deux.
                (FileKind::JuliaManifest, Some(folder)) => folder.into(),
                _ => file.into(),
            });
        }
    }
    arguments
}

/// RG-260 : tout l'environnement de Trivy. Les variables `TRIVY_*` n'y sont pas. RG-258 : ses dossiers
/// personnel et temporaire sont dans celui de l'appli. Trivy y chercherait sinon les réglages de
/// Docker et le dépôt local de Maven, qui changent ses résultats.
pub fn environment(
    current: impl IntoIterator<Item = (OsString, OsString)>,
    folders: &Folders,
) -> Vec<(OsString, OsString)> {
    let is_kept = |name: &OsStr| {
        let name = name.to_string_lossy();
        KEPT_VARIABLES
            .iter()
            .any(|kept| name.eq_ignore_ascii_case(kept))
    };
    let mut variables: Vec<_> = current
        .into_iter()
        .filter(|(name, _)| is_kept(name))
        .collect();
    for name in ["TMP", "TEMP", "TMPDIR"] {
        variables.push((name.into(), folders.temporary.clone().into()));
    }
    for name in ["USERPROFILE", "HOME", "APPDATA", "LOCALAPPDATA"] {
        variables.push((name.into(), folders.home.clone().into()));
    }
    variables
}
