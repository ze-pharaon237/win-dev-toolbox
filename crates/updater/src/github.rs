//! La dernière version publiée du dépôt officiel (RG-51).

use serde::Deserialize;
use update_protocol::{Digest, Failure, Version};

use crate::http::{Fetched, Transport, fetch};

#[cfg(test)]
#[path = "github_test.rs"]
mod github_test;

/// Ni brouillon ni préversion : GitHub ne donne ici que la dernière version définitive.
const LATEST: &str = "https://api.github.com/repos/ze-pharaon237/win-dev-toolbox/releases/latest";
const DOWNLOADS: &str = "https://github.com/ze-pharaon237/win-dev-toolbox/releases/download";
/// La réponse fait quelques Ko. Au-delà, ce n'est pas celle attendue.
const MAX_ANSWER: usize = 1024 * 1024;

/// Seulement les champs utiles de la réponse.
#[derive(Deserialize)]
struct Answer {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    /// « sha256:… », calculée par GitHub à l'envoi du fichier.
    digest: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Release {
    pub version: Version,
    pub digest: Digest,
    pub url: String,
}

/// La version publiée, si elle est plus récente que `current`.
pub fn newer_release(
    network: &dyn Transport,
    current: Version,
) -> Result<Option<Release>, Failure> {
    let mut body = Vec::new();
    let fetched = fetch(network, LATEST, MAX_ANSWER, &mut |bytes| {
        body.extend_from_slice(bytes);
        Ok(())
    })?;
    // Aucune version n'est encore publiée.
    if fetched == Fetched::NotFound {
        return Ok(None);
    }
    read(&body, current)
}

fn read(body: &[u8], current: Version) -> Result<Option<Release>, Failure> {
    let answer: Answer = serde_json::from_slice(body).map_err(|_| Failure::Invalid)?;
    let tag = &answer.tag_name;
    let version = tag.strip_prefix('v').and_then(|text| text.parse().ok());
    let version: Version = version.ok_or(Failure::Invalid)?;
    if version <= current {
        return Ok(None);
    }
    let name = format!("NgBlays-DevToolBox-{version}-setup.exe");
    let asset = answer.assets.into_iter().find(|asset| asset.name == name);
    let digest = asset.and_then(|asset| asset.digest);
    let digest = digest
        .as_deref()
        .and_then(|text| text.strip_prefix("sha256:"));
    // Sans empreinte annoncée, rien ne peut être contrôlé : la version est refusée.
    let digest = digest.and_then(|text| text.parse().ok());
    Ok(Some(Release {
        version,
        digest: digest.ok_or(Failure::Invalid)?,
        // L'adresse est construite ici, et non lue dans la réponse.
        url: format!("{DOWNLOADS}/v{version}/{name}"),
    }))
}
