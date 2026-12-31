//! Ce qui est placé dans quoi : les niveaux des lignes (RG-333). Sans egui (RG-19).
//! Une ligne appartient à la dernière ligne d'un niveau plus petit au-dessus d'elle. Elle est à sa place
//! si son niveau ne dépasse pas `allowed_after` de la ligne juste au-dessus.

use std::{ops::Range, sync::Arc};

use super::{line::Line, line_kind::LineKind};

#[cfg(test)]
#[path = "outline_test.rs"]
mod outline_test;

/// RG-333 : dix niveaux, de 0 à 9.
pub const DEEPEST: u8 = 9;

/// Le plus grand niveau possible sous cette ligne.
pub fn allowed_after(previous: Option<&Line>) -> u8 {
    match previous {
        None => 0,
        Some(line) if line.kind().is_container() => (line.level() + 1).min(DEEPEST),
        Some(line) => line.level(),
    }
}

/// Vrai si un bloc de code commence à cette ligne.
pub fn starts_block(lines: &[Arc<Line>], line: usize) -> bool {
    let LineKind::Code(code) = lines[line].kind() else {
        return false;
    };
    let above = line.checked_sub(1).map(|above| &lines[above]);
    code.starts_block
        || above.is_none_or(|above| !above.kind().is_code() || above.level() != lines[line].level())
}

/// Le bloc de code qui contient cette ligne.
pub fn block(lines: &[Arc<Line>], line: usize) -> Range<usize> {
    let mut start = line;
    while start > 0 && !starts_block(lines, start) {
        start -= 1;
    }
    start..block_end(lines, line)
}

/// Où finit le bloc de code de cette ligne.
pub fn block_end(lines: &[Arc<Line>], line: usize) -> usize {
    let mut end = line + 1;
    while end < lines.len() && lines[end].kind().is_code() && !starts_block(lines, end) {
        end += 1;
    }
    end
}

/// L'élément entier : un bloc de code, ou une ligne avec tout ce qui est placé dessous.
pub fn element(lines: &[Arc<Line>], line: usize) -> Range<usize> {
    if lines[line].kind().is_code() {
        return block(lines, line);
    }
    let level = lines[line].level();
    let below = lines[line + 1..].iter();
    line..line + 1 + below.take_while(|below| below.level() > level).count()
}

/// Quelque chose est placé sous cette ligne.
pub fn has_content(lines: &[Arc<Line>], line: usize) -> bool {
    let next = lines.get(line + 1);
    next.is_some_and(|next| next.level() > lines[line].level())
}

/// Les lignes qui contiennent celle-ci, de la plus proche à la plus lointaine.
pub fn ancestors(lines: &[Arc<Line>], line: usize) -> impl Iterator<Item = usize> + '_ {
    let mut level = lines[line].level();
    let mut at = line;
    std::iter::from_fn(move || {
        while level > 0 && at > 0 {
            at -= 1;
            if lines[at].level() < level {
                level = lines[at].level();
                return Some(at);
            }
        }
        None
    })
}

/// L'élément voisin, dans le même conteneur (RG-385).
pub fn previous_sibling(lines: &[Arc<Line>], element: &Range<usize>) -> Option<Range<usize>> {
    let level = lines[element.start].level();
    let above = (0..element.start).rev();
    let mut above = above.skip_while(|line| lines[*line].level() > level);
    let line = above.next()?;
    (lines[line].level() == level).then(|| self::element(lines, line))
}

pub fn next_sibling(lines: &[Arc<Line>], element: &Range<usize>) -> Option<Range<usize>> {
    let next = lines.get(element.end)?;
    (next.level() == lines[element.start].level()).then(|| self::element(lines, element.end))
}

/// Déplace des lignes de quelques niveaux, sans dépasser les limites.
pub fn shifted(lines: &[Arc<Line>], by: i16) -> Vec<Arc<Line>> {
    let lines = lines.iter().map(|line| {
        let level = (i16::from(line.level()) + by).clamp(0, i16::from(DEEPEST));
        // Bornée juste au-dessus.
        let level = u8::try_from(level).unwrap_or_default();
        if level == line.level() {
            return Arc::clone(line);
        }
        let mut line = Line::clone(line);
        line.set_level(level);
        Arc::new(line)
    });
    lines.collect()
}

/// Remet à leur place des lignes qui ont perdu leur conteneur : elles remontent ensemble. `previous` est
/// la ligne juste au-dessus.
pub fn settle(previous: Option<&Line>, lines: &mut [Arc<Line>]) {
    let mut allowed = allowed_after(previous);
    let mut at = 0;
    while at < lines.len() {
        let level = lines[at].level();
        if level > allowed {
            let group = lines[at..].iter().take_while(|line| line.level() >= level);
            let end = at + group.count();
            let by = i16::from(allowed) - i16::from(level);
            let moved = shifted(&lines[at..end], by);
            lines[at..end].clone_from_slice(&moved);
        }
        allowed = allowed_after(Some(&lines[at]));
        at += 1;
    }
}

/// Combien de lignes de `lines`, placées sous `previous`, ont perdu leur conteneur.
pub fn orphans(previous: Option<&Line>, lines: &[Arc<Line>]) -> usize {
    let mut allowed = allowed_after(previous);
    let mut count = 0;
    while let Some(first) = lines.get(count).filter(|line| line.level() > allowed) {
        let group = lines[count..].iter();
        count += group
            .take_while(|line| line.level() >= first.level())
            .count();
        // Le groupe remonte : sa dernière ligne aussi.
        let mut last = Line::clone(&lines[count - 1]);
        last.set_level(last.level() + allowed - first.level());
        allowed = allowed_after(Some(&last));
    }
    count
}
