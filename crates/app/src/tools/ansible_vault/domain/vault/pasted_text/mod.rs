//! Trouve le vault dans un texte collé : le contenu d'un fichier, ou un bloc YAML (RG-175, RG-180 à
//! RG-182), et où il est écrit, pour ne remplacer que lui (RG-223). Trouve aussi tous ceux d'un YAML
//! (RG-204). Sans egui (RG-19).

use std::ops::Range;

use super::reading::Problem;

#[cfg(test)]
#[path = "pasted_text_test.rs"]
mod pasted_text_test;

/// Le début de la première ligne d'un vault.
pub const MARKER: &str = "$ANSIBLE_VAULT";
/// L'ancienne écriture commence par la nouvelle : une seule recherche suffit (RG-180).
pub const TAG: &str = "!vault";
const OLD_TAG_END: &str = "-encrypted";
/// RG-178 : les versions lues.
const VERSIONS: [&str; 2] = ["1.1", "1.2"];
pub const CIPHER: &str = "AES256";
/// Au-delà, ce n'est pas un nom de version ou de chiffrement : il n'est pas répété à l'écran (RG-15).
const LONGEST_NAME: usize = 16;

/// Les places sont en octets dans le texte collé.
#[derive(Debug, PartialEq, Eq)]
pub struct Pasted {
    /// Les chiffres hexadécimaux du vault, sans espace ni retour à la ligne.
    pub digits: String,
    /// F-42 : l'étiquette, vide s'il n'y en a pas.
    pub label: String,
    /// La première ligne du vault, sans les espaces autour.
    pub header: Range<usize>,
    /// Tout ce que le vault occupe, ligne `!vault` comprise.
    pub place: Range<usize>,
    /// Absent si le vault n'est pas une valeur YAML.
    pub block: Option<Block>,
}

/// Ce qui entoure les chiffres d'une valeur YAML.
#[derive(Debug, PartialEq, Eq)]
pub struct Block {
    /// La ligne jusqu'à `!vault` : `  - db_password: `.
    pub before: String,
    /// Dans `before`, la fin des espaces et des tirets de liste.
    pub name_start: usize,
    /// Le nom tel qu'il est écrit, vide s'il n'y en a pas.
    pub name: String,
    /// Le commentaire au bout de la ligne, avec son `#`.
    pub comment: String,
    /// Les espaces devant le vault.
    pub indentation: String,
    pub line_end: &'static str,
    /// RG-182 : écrit avec `>`.
    pub is_folded: bool,
}

/// RG-204 : un vault parmi ceux d'un YAML.
pub struct Found {
    /// Celle de `!vault`, ou du vault s'il n'est pas une valeur YAML. La première est la ligne 1.
    pub line: usize,
    pub name: String,
    /// Lue même si le vault est abîmé.
    pub label: String,
    /// Écrit après `!vault |`.
    pub is_value: bool,
    pub vault: Result<Pasted, Problem>,
}

/// Une ligne sans son retour à la ligne, et sa place.
struct Line<'a> {
    text: &'a str,
    start: usize,
}

impl Line<'_> {
    fn is_blank(&self) -> bool {
        self.text.trim().is_empty()
    }

    fn end(&self) -> usize {
        self.start + self.text.len()
    }
}

/// Le seul vault du texte.
pub fn find(text: &str) -> Result<Pasted, Problem> {
    let lines = cut(text);
    let mut starts = headers(&lines);
    let first = starts.next().ok_or(Problem::NotAVault)?;
    // RG-181
    let others = starts.count();
    if others > 0 {
        return Err(Problem::Several(others + 1));
    }
    read_vault(text, &lines, first)
}

/// RG-204 : tous les vaults du texte, dans l'ordre. Un vault abîmé n'empêche pas de lire les autres.
pub fn find_all(text: &str) -> Vec<Found> {
    let lines = cut(text);
    headers(&lines)
        .map(|first| {
            let tag = tag_line(&lines, first);
            let label = lines[first].text.split(';').nth(3).unwrap_or_default();
            Found {
                line: 1 + tag.as_ref().map_or(first, |(line, _)| *line),
                is_value: tag.is_some(),
                name: tag.map(|(_, block)| block.name).unwrap_or_default(),
                label: label.trim().to_owned(),
                vault: read_vault(text, &lines, first),
            }
        })
        .collect()
}

/// RG-550 : un vault en version 1.1 a une étiquette. Ansible ne la lit qu'à partir de la 1.2.
pub fn has_ignored_label(text: &str) -> bool {
    text.lines().any(|line| {
        let mut parts = line.trim().split(';').map(str::trim);
        parts.next() == Some(MARKER)
            && parts.next() == Some(VERSIONS[0])
            && parts.nth(1).is_some_and(|label| !label.is_empty())
    })
}

fn cut(text: &str) -> Vec<Line<'_>> {
    let mut start = 0;
    text.split_inclusive('\n')
        .map(|line| {
            let place = start;
            start += line.len();
            Line {
                text: line.trim_end_matches(['\r', '\n']),
                start: place,
            }
        })
        .collect()
}

/// Les premières lignes des vaults. Celle d'un vault mis en commentaire commence par `#`.
fn headers(lines: &[Line<'_>]) -> impl Iterator<Item = usize> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.text.trim().starts_with(MARKER))
        .map(|(index, _)| index)
}

/// La ligne `!vault |` d'un vault, s'il est une valeur YAML.
fn tag_line(lines: &[Line<'_>], first: usize) -> Option<(usize, Block)> {
    let line = lines[..first].iter().rposition(|line| !line.is_blank())?;
    Some((line, read_block(lines[line].text)?))
}

/// `first` est la première ligne du vault.
fn read_vault(text: &str, lines: &[Line<'_>], first: usize) -> Result<Pasted, Problem> {
    let header = &lines[first];
    let label = check_header(header.text.trim())?;
    let (digits, end) = read_digits(&lines[first..])?;
    let header_start = header.start + indentation(header.text);
    let mut place_start = header.start;
    let block = tag_line(lines, first).map(|(line, mut block)| {
        place_start = lines[line].start;
        header.text[..indentation(header.text)].clone_into(&mut block.indentation);
        if text[header.end()..].starts_with("\r\n") {
            block.line_end = "\r\n";
        }
        block
    });
    Ok(Pasted {
        digits,
        label,
        header: header_start..header_start + header.text.trim().len(),
        place: place_start..end,
        block,
    })
}

/// RG-190 : ce texte est un vault, et rien d'autre. Ansible refuse aussi de chiffrer ce qui commence
/// comme un vault.
pub fn is_only_a_vault(text: &str) -> bool {
    text.trim_start().starts_with(MARKER)
        || find(text).is_ok_and(|pasted| {
            let around = [&text[..pasted.place.start], &text[pasted.place.end..]];
            around.iter().all(|part| part.trim().is_empty())
        })
}

/// RG-178 : `$ANSIBLE_VAULT;1.2;AES256;étiquette`. Rend l'étiquette.
fn check_header(header: &str) -> Result<String, Problem> {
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
    Ok(parts.next().unwrap_or_default().to_owned())
}

fn is_name(text: &str) -> bool {
    let is_allowed = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_');
    (1..=LONGEST_NAME).contains(&text.len()) && text.bytes().all(is_allowed)
}

/// Les lignes qui suivent la première, et où finit la dernière. Dans un YAML, le vault s'arrête à la
/// clé suivante.
fn read_digits(lines: &[Line<'_>]) -> Result<(String, usize), Problem> {
    let Some((header, body)) = lines.split_first() else {
        return Err(Problem::Damaged);
    };
    let margin = indentation(header.text);
    let mut digits = String::new();
    let mut end = header.end();
    for line in body {
        let content = line.text.trim();
        if content.is_empty() {
            continue;
        }
        if content.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            digits += content;
            end = line.end();
        } else if indentation(line.text) < margin || is_yaml(content) {
            break;
        } else {
            return Err(Problem::Damaged);
        }
    }
    Ok((digits, end))
}

fn indentation(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Une clé, un élément de liste, un commentaire ou la fin du document.
fn is_yaml(content: &str) -> bool {
    content.contains(':') || content.starts_with(['#', '-']) || content == "..."
}

/// RG-180, RG-182 : la ligne `nom: !vault |`, avec ou sans nom, et peut-être un commentaire. Son
/// indentation et ses fins de ligne sont celles du vault, que cette ligne ne connaît pas.
fn read_block(line: &str) -> Option<Block> {
    let (before, after) = line.split_once(TAG)?;
    let after = after.strip_prefix(OLD_TAG_END).unwrap_or(after);
    let style = after.trim_start();
    let is_folded = style.starts_with('>');
    if !is_folded && !style.starts_with('|') {
        return None;
    }
    let comment = style.find(" #").map_or("", |at| style[at..].trim());
    // Les tirets d'une liste, avec leurs espaces : `- - nom`.
    let mut name_start = indentation(before);
    while before[name_start..].starts_with("- ") {
        name_start += 1;
        name_start += indentation(&before[name_start..]);
    }
    let name = before[name_start..].trim_end().strip_suffix(':');
    Some(Block {
        before: before.to_owned(),
        name_start,
        name: name.unwrap_or_default().trim_end().to_owned(),
        comment: comment.to_owned(),
        indentation: String::new(),
        line_end: "\n",
        is_folded,
    })
}
