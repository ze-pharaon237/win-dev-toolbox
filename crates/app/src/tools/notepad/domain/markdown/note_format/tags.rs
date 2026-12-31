//! Les balises d'un texte : couleur, surlignage, taille et souligné (RG-359). Sans egui (RG-19).

use crate::tools::notepad::domain::text::style::{Highlight, Size, Style, TextColor};

/// La plus longue balise connue est bien plus courte. Évite de parcourir toute une ligne pour chaque `<`.
const LONGEST_TAG: usize = 24;
/// Celles qui ont une valeur : couleur, surlignage et taille.
const WITH_VALUE: [&str; 3] = ["c", "m", "s"];

/// Ce qui est entre `<` et `>`, au début de `rest`.
fn inside(rest: &str) -> Option<&str> {
    let inside = rest.strip_prefix('<')?;
    let mut bytes = inside.bytes().take(LONGEST_TAG);
    let end = bytes.position(|byte| byte == b'>')?;
    Some(&inside[..end])
}

/// RG-465 : une balise de l'appli avec une valeur qu'elle ne connaît pas, comme `<c:bleu>`.
pub fn has_unknown_value(rest: &str) -> bool {
    let tag = inside(rest).and_then(|inside| inside.split_once(':'));
    tag.is_some_and(|(letter, value)| {
        WITH_VALUE.contains(&letter)
            && value
                .chars()
                .all(|each| each.is_alphanumeric() || each == '-')
            && read_tag(rest, Style::default()).is_none()
    })
}

/// RG-465 : une balise de cette ligne n'est pas encore fermée.
pub fn is_open(style: Style) -> bool {
    style.color.is_some()
        || style.highlight.is_some()
        || style.size != Size::Normal
        || style.underline
}

/// `None` pour une balise inconnue : elle s'affiche comme du texte (RG-359).
pub fn read_tag(rest: &str, mut style: Style) -> Option<(usize, Style)> {
    let inside = inside(rest)?;
    match inside {
        "u" => style.underline = true,
        "/u" => style.underline = false,
        "/c" => style.color = None,
        "/m" => style.highlight = None,
        "/s" => style.size = Size::Normal,
        tag => {
            let (letter, name) = tag.split_once(':')?;
            match letter {
                "c" => {
                    let mut all = TextColor::ALL.into_iter();
                    style.color = Some(all.find(|color| color_name(*color) == name)?);
                }
                "m" => {
                    let mut all = Highlight::ALL.into_iter();
                    let found = all.find(|highlight| highlight_name(*highlight) == name)?;
                    style.highlight = Some(found);
                }
                "s" => {
                    style.size = read_size(name)?;
                }
                _ => return None,
            }
        }
    }
    // « < » et « > ».
    Some((inside.len() + 2, style))
}

// --- Les noms écrits dans le fichier : ils ne changent plus ---

pub fn color_name(color: TextColor) -> &'static str {
    match color {
        TextColor::Red => "red",
        TextColor::Orange => "orange",
        TextColor::Green => "green",
        TextColor::Blue => "blue",
        TextColor::Gray => "gray",
    }
}

pub fn highlight_name(highlight: Highlight) -> &'static str {
    match highlight {
        Highlight::Yellow => "yellow",
        Highlight::Green => "green",
        Highlight::Blue => "blue",
        Highlight::Red => "red",
    }
}

/// RG-521 : jusqu'à la version 2, il n'y avait que deux titres.
fn read_size(name: &str) -> Option<Size> {
    match name {
        "title" => Some(Size::H1),
        "large" => Some(Size::H2),
        _ => {
            let mut all = Size::ALL.into_iter();
            all.find(|size| size.written_name() == Some(name))
        }
    }
}
