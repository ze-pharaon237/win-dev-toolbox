//! Le texte du détail, avec ses couleurs, et ce que désigne chacune de ses parties (RG-271, RG-273).

use std::{collections::HashSet, ops::Range};

use eframe::egui::{
    FontSelection, Stroke, TextStyle, Ui,
    text::{LayoutJob, TextFormat},
};

use crate::{
    tools::trivy::{
        domain::{
            library_groups::LibraryGroup,
            report::{Severity, Vulnerability},
            version::Ecosystem,
        },
        texts::Texts,
    },
    ui::theme::Color,
};

use super::super::severity_color;

/// Une vraie flèche, et non une icône : elle se copie avec le texte. Segoe UI l'a, mais pas la police
/// intégrée qui la remplace (ADR 0005).
const ARROW: char = '→';
const PLAIN_ARROW: &str = "->";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `place` : dans la liste des groupes.
    Library { place: usize, is_folded: bool },
    /// `place` : dans le résultat.
    Vulnerability {
        place: usize,
        severity: Severity,
        is_opened: bool,
    },
    /// Ce qu'une vulnérabilité dépliée montre en plus.
    Details { severity: Severity },
}

/// Une partie du texte, sur une ou plusieurs lignes.
pub struct Block {
    pub kind: Kind,
    /// Son premier caractère.
    start: usize,
    /// RG-273 : les caractères de l'identifiant. Vide s'il n'a pas de lien.
    pub link: Range<usize>,
}

pub struct Content {
    pub job: LayoutJob,
    pub blocks: Vec<Block>,
}

impl Content {
    /// La partie qui contient ce caractère, et sa place.
    pub fn block_at(&self, letter: usize) -> Option<(usize, &Block)> {
        let after = self.blocks.partition_point(|block| block.start <= letter);
        let index = after.checked_sub(1)?;
        Some((index, &self.blocks[index]))
    }
}

pub struct Writer<'a> {
    pub texts: &'a Texts,
    pub found: &'a [Vulnerability],
    pub ecosystem: Ecosystem,
    pub folded: &'a HashSet<(String, String)>,
    pub opened: &'a HashSet<usize>,
}

/// Le texte en cours d'écriture. `letters` : son nombre de caractères.
struct Draft {
    content: Content,
    letters: usize,
    format: TextFormat,
    arrow: String,
}

impl Draft {
    fn start(&mut self, kind: Kind) {
        if self.letters > 0 {
            self.add("\n", self.format.color);
        }
        self.content.blocks.push(Block {
            kind,
            start: self.letters,
            link: 0..0,
        });
    }

    fn add(&mut self, text: &str, color: Color) {
        let format = TextFormat {
            color,
            ..self.format.clone()
        };
        self.add_with(text, format);
    }

    /// La version à installer.
    fn add_version(&mut self, version: &str, color: Color) {
        self.add(&format!(" {} {version}", self.arrow), color);
    }

    fn add_with(&mut self, text: &str, format: TextFormat) {
        self.letters += text.chars().count();
        self.content.job.append(text, 0.0, format);
    }

    fn add_link(&mut self, text: &str, color: Color) {
        let start = self.letters;
        let format = TextFormat {
            color,
            underline: Stroke::new(1.0, color),
            ..self.format.clone()
        };
        self.add_with(text, format);
        if let Some(block) = self.content.blocks.last_mut() {
            block.link = start..self.letters;
        }
    }
}

impl Writer<'_> {
    pub fn write(&self, ui: &Ui, groups: &[LibraryGroup]) -> Content {
        let visuals = ui.visuals();
        let font_id = FontSelection::from(TextStyle::Body).resolve(ui.style());
        let has_arrow = ui.fonts_mut(|fonts| fonts.has_glyph(&font_id, ARROW));
        let mut draft = Draft {
            content: Content {
                job: LayoutJob::default(),
                blocks: Vec::new(),
            },
            letters: 0,
            format: TextFormat {
                font_id,
                color: visuals.text_color(),
                ..TextFormat::default()
            },
            arrow: if has_arrow {
                ARROW.to_string()
            } else {
                PLAIN_ARROW.to_owned()
            },
        };
        for (place, group) in groups.iter().enumerate() {
            let key = (group.library.clone(), group.installed.clone());
            let is_folded = self.folded.contains(&key);
            draft.start(Kind::Library { place, is_folded });
            self.write_library(ui, &mut draft, group);
            if !is_folded {
                for &place in &group.shown {
                    self.write_vulnerability(ui, &mut draft, place);
                }
            }
        }
        draft.content
    }

    /// « Critique  log4j-core 2.14.1 → 2.17.1 · 8 vulnérabilités »
    fn write_library(&self, ui: &Ui, draft: &mut Draft, group: &LibraryGroup) {
        let visuals = ui.visuals();
        let (strong, weak) = (visuals.text_color(), visuals.weak_text_color());
        let severity = self.texts.severity_name(group.worst);
        draft.add(severity, severity_color::color(ui, group.worst));
        draft.add(&format!("  {}", group.library), strong);
        draft.add(&format!(" {}", group.installed), weak);
        if let Some(version) = &group.proposed {
            draft.add_version(version, strong);
        }
        let count = group.shown.len();
        if group.without_fix < count {
            draft.add(&format!(" · {}", self.texts.found(count)), weak);
        }
        if group.without_fix > 0 {
            let text = self.texts.without_fix(group.without_fix);
            draft.add(&format!(" · {text}"), weak);
        }
    }

    fn write_vulnerability(&self, ui: &Ui, draft: &mut Draft, place: usize) {
        let visuals = ui.visuals();
        let (strong, weak) = (visuals.text_color(), visuals.weak_text_color());
        let one = &self.found[place];
        let severity = one.severity;
        let is_opened = self.opened.contains(&place);
        draft.start(Kind::Vulnerability {
            place,
            severity,
            is_opened,
        });
        if one.link.is_empty() {
            draft.add(&one.id, strong);
        } else {
            draft.add_link(&one.id, visuals.hyperlink_color);
        }
        if !one.title.is_empty() {
            draft.add(&format!("  {}", on_one_line(&one.title)), strong);
        }
        match one.proposed(self.ecosystem) {
            Some(version) => draft.add_version(&version, weak),
            None => draft.add(&format!("  {}", self.texts.no_fix), visuals.warn_fg_color),
        }
        if is_opened {
            draft.start(Kind::Details { severity });
            draft.add(&self.details(one), weak);
        }
    }

    /// RG-273 : description, versions corrigées, source et dates. Les textes de Trivy restent en anglais.
    fn details(&self, one: &Vulnerability) -> String {
        let texts = self.texts;
        let labelled = [
            (&texts.fixed_versions, one.fixed.clone()),
            (&texts.source, one.source().to_owned()),
            (&texts.published, texts.day(&one.published)),
            (&texts.modified, texts.day(&one.modified)),
        ];
        let labelled = labelled.into_iter().filter(|(_, value)| !value.is_empty());
        let labelled: Vec<_> = labelled
            .map(|(label, value)| label.replace("{value}", &value))
            .collect();
        let description = one.description.replace('\r', "");
        let parts = [description.trim().to_owned(), labelled.join(" · ")];
        let parts: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
        parts.join("\n")
    }
}

fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
