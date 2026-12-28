//! Trouve le vault dans un texte collé : le contenu d'un fichier, ou un bloc YAML (RG-175, RG-180 à
//! RG-182). Sans egui (RG-19).

use super::reading::Problem;

#[cfg(test)]
#[path = "pasted_text_test.rs"]
mod pasted_text_test;

/// Le début de la première ligne d'un vault.
const MARKER: &str = "$ANSIBLE_VAULT";
/// L'ancienne écriture commence par la nouvelle : une seule recherche suffit (RG-180).
const TAG: &str = "!vault";
const OLD_TAG_END: &str = "-encrypted";
/// RG-178 : les versions lues.
const VERSIONS: [&str; 2] = ["1.1", "1.2"];
const CIPHER: &str = "AES256";
/// Au-delà, ce n'est pas un nom de version ou de chiffrement : il n'est pas répété à l'écran (RG-15).
const LONGEST_NAME: usize = 16;

#[derive(Debug, PartialEq, Eq)]
pub struct Pasted {
    /// Les chiffres hexadécimaux du vault, sans espace ni retour à la ligne.
    pub digits: String,
    /// RG-182 : écrit avec `>`.
    pub is_folded: bool,
}

pub fn find(text: &str) -> Result<Pasted, Problem> {
    let lines: Vec<_> = text.lines().collect();
    let mut starts = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.trim().starts_with(MARKER))
        .map(|(index, _)| index);
    let start = starts.next().ok_or(Problem::NotAVault)?;
    // RG-181
    let others = starts.count();
    if others > 0 {
        return Err(Problem::Several(others + 1));
    }
    check_header(lines[start].trim())?;
    let before = lines[..start].iter().rfind(|line| !line.trim().is_empty());
    Ok(Pasted {
        digits: read_digits(&lines[start..])?,
        is_folded: before.is_some_and(|line| is_folded(line)),
    })
}

/// RG-178 : `$ANSIBLE_VAULT;1.2;AES256;étiquette`.
fn check_header(header: &str) -> Result<(), Problem> {
    let mut parts = header.split(';').map(str::trim).skip(1);
    let version = parts.next().unwrap_or_default();
    let cipher = parts.next().unwrap_or_default();
    if !is_name(version) || !is_name(cipher) {
        return Err(Problem::Damaged);
    }
    if !VERSIONS.contains(&version) {
        return Err(Problem::UnsupportedVersion(version.to_owned()));
    }
    if cipher != CIPHER {
        return Err(Problem::UnsupportedCipher(cipher.to_owned()));
    }
    Ok(())
}

fn is_name(text: &str) -> bool {
    let is_allowed = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_');
    (1..=LONGEST_NAME).contains(&text.len()) && text.bytes().all(is_allowed)
}

/// Les lignes qui suivent la première. Dans un YAML, le vault s'arrête à la clé suivante.
fn read_digits(lines: &[&str]) -> Result<String, Problem> {
    let Some((header, body)) = lines.split_first() else {
        return Err(Problem::Damaged);
    };
    let margin = indentation(header);
    let mut digits = String::new();
    for line in body {
        let content = line.trim();
        if content.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            digits += content;
        } else if indentation(line) < margin || is_yaml(content) {
            break;
        } else {
            return Err(Problem::Damaged);
        }
    }
    Ok(digits)
}

fn indentation(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Une clé, un élément de liste, un commentaire ou la fin du document.
fn is_yaml(content: &str) -> bool {
    content.contains(':') || content.starts_with(['#', '-']) || content == "..."
}

/// RG-180, RG-182 : la ligne `nom: !vault >`, avec ou sans nom, et peut-être un commentaire.
fn is_folded(line: &str) -> bool {
    let Some((_, after)) = line.split_once(TAG) else {
        return false;
    };
    let after = after.strip_prefix(OLD_TAG_END).unwrap_or(after);
    after.trim_start().starts_with('>')
}
