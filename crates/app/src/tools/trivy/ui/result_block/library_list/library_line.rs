//! La ligne d'une bibliothèque : la pire gravité, son nom, puis ses versions à droite (RG-271, RG-513,
//! RG-514).

use eframe::egui::Rangef;

use super::{
    content::{
        BETWEEN, COLUMN_GAP, Draft, Kind, LEAST_TEXT, LIBRARY_PADDING, PILL_LEFT, PILL_WIDTH,
        RIGHT, Writer,
    },
    lines::{self, Line, Piece},
};
use crate::{
    tools::trivy::{domain::results::library_groups::LibraryGroup, themes, ui::severity_color},
    ui::theme,
};

const NAME_LEFT: f32 = PILL_LEFT + PILL_WIDTH + 12.0;
/// La place de « 12 CVE ».
const COUNT_WIDTH: f32 = 58.0;
/// Autour de la version à installer.
const BADGE_PADDING: f32 = 8.0;
const CARD_GAP: f32 = 12.0;

impl Writer<'_> {
    /// « Critique  log4j-core  2.14.1 → 2.17.1  8 CVE ». Un nom trop long passe à la ligne : les versions
    /// sont alors sur la dernière.
    pub(super) fn write_library(
        &self,
        draft: &mut Draft,
        place: usize,
        group: &LibraryGroup,
        is_folded: bool,
    ) {
        let visuals = self.ui.visuals();
        let warning = visuals.warn_fg_color;
        // De droite à gauche pour les places, mais de gauche à droite dans le texte.
        let end = self.width - RIGHT;
        let count = self.texts.cves(group.shown.len());
        let count_left = end - self.width_of(&count, &self.weak());
        let version_right = end - COUNT_WIDTH - BADGE_PADDING;
        let (version, version_format) = match &group.proposed {
            Some(version) => {
                let color = theme::tool_color(visuals, themes::FIXED_VERSION);
                (&**version, self.bold(color))
            }
            None => (&*self.texts.no_fix, self.colored(warning)),
        };
        let version_left = version_right - self.width_of(version, &version_format);
        let installed = match group.proposed {
            Some(_) => format!("{} {}", group.installed, self.arrow()),
            None => group.installed.clone(),
        };
        let installed_left =
            version_left - 2.0 * BADGE_PADDING - self.width_of(&installed, &self.weak());
        // RG-271 : seulement s'il y a aussi une version à installer, sinon c'est elle qui le dit.
        let has_both = group.without_fix > 0 && group.proposed.is_some();
        let without_fix = has_both.then(|| self.texts.without_fix(group.without_fix));
        let without_fix_format = self.small(self.colored(warning));
        let without_fix_width = without_fix.as_ref().map_or(0.0, |text| {
            self.width_of(text, &without_fix_format) + COLUMN_GAP
        });

        let name_format = self.bold(visuals.text_color());
        let room = installed_left - without_fix_width - COLUMN_GAP - NAME_LEFT;
        let room = room.max(LEAST_TEXT);
        let names = lines::wrapped(self.ui, &group.library, &name_format, room);

        let searched = self.searched_in(&group.library);
        let mut written = 0;
        let is_first = draft.lines.is_empty();
        let index = draft.blocks.len();
        draft.start(Kind::Library {
            place,
            worst: group.worst,
            is_folded,
        });
        let last = names.len().saturating_sub(1);
        for (row, (name, _)) in names.into_iter().enumerate() {
            let mut line = Line::default();
            if row == 0 {
                line.gap = if is_first { 0.0 } else { CARD_GAP };
                line.above = LIBRARY_PADDING;
                let severity = self.texts.severity_name(group.worst);
                let format = self.small(self.bold(severity_color::color(self.ui, group.worst)));
                let margin = (PILL_WIDTH - self.width_of(severity, &format)) / 2.0;
                line.add(severity, format, PILL_LEFT + margin);
                line.add(BETWEEN, self.format(), 0.0);
            }
            let name_width = self.width_of(&name, &name_format);
            let length = name.chars().count();
            let piece = Piece {
                text: name,
                format: name_format.clone(),
                left: NAME_LEFT,
            };
            line.pieces.extend(self.marked(piece, written, &searched));
            written += length;
            if row == last {
                line.ends = true;
                line.below = LIBRARY_PADDING;
                line.add(BETWEEN, self.format(), 0.0);
                if let Some(text) = &without_fix {
                    let left = NAME_LEFT + name_width + COLUMN_GAP;
                    line.add(text, without_fix_format.clone(), left);
                    line.add(BETWEEN, self.format(), 0.0);
                }
                line.add(&installed, self.weak(), installed_left);
                line.add(BETWEEN, self.format(), 0.0);
                if group.proposed.is_some() {
                    let start = draft.letters + line.text().chars().count() - 1;
                    let block = &mut draft.blocks[index];
                    block.version = start..start + version.chars().count();
                    let badge = Rangef::new(version_left, version_right);
                    block.badge = Some(badge.expand(BADGE_PADDING));
                }
                line.add(version, version_format.clone(), version_left);
                line.add(BETWEEN, self.format(), 0.0);
                line.add(&count, self.weak(), count_left);
            }
            draft.add(line);
        }
    }
}
