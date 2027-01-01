//! Les couleurs d'une ligne de code (RG-343, RG-379, RG-437). Un commentaire peut commencer sur une ligne et finir
//! sur une autre : chaque ligne retient ce qui continue après elle.

use std::ops::Range;

use eframe::egui::{Visuals, text::LayoutJob};

use crate::{
    core::code_colors::{self, Carried, CodeToken},
    tools::notepad::{
        domain::text::{line::Line, line_kind::LineKind},
        ui::formatted_text,
    },
};

pub struct LineColors {
    before: Carried,
    after: Carried,
    /// Où finit chaque morceau, en octets. Des morceaux voisins de même couleur n'en font qu'un.
    ends: Box<[(usize, CodeToken)]>,
}

impl LineColors {
    pub fn read(line: &Line, before: Carried) -> Self {
        let written = match line.kind() {
            LineKind::Code(code) => code.language.as_deref(),
            _ => None,
        };
        let mut ends: Vec<(usize, CodeToken)> = Vec::new();
        let after = code_colors::read_line(written, line.text(), &before, |end, token| match ends
            .last_mut()
        {
            Some((last, same)) if *same == token => *last = end,
            _ => ends.push((end, token)),
        });
        Self {
            before,
            after,
            ends: ends.into(),
        }
    }

    pub fn before(&self) -> &Carried {
        &self.before
    }

    pub fn after(&self) -> &Carried {
        &self.after
    }

    /// Ajoute cette partie de la ligne, chaque morceau dans sa couleur.
    pub fn append(&self, job: &mut LayoutJob, visuals: &Visuals, line: &Line, range: Range<usize>) {
        let first = self.ends.partition_point(|(end, _)| *end <= range.start);
        let mut start = range.start;
        for (end, token) in &self.ends[first..] {
            if start >= range.end {
                break;
            }
            let end = (*end).min(range.end);
            let format = formatted_text::code_format(visuals, *token);
            job.append(&line.text()[start..end], 0.0, format);
            start = end;
        }
    }
}
