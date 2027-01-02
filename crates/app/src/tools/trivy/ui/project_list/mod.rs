//! La liste des scans, par dossier, par projet et par tag (F-53, F-54, F-88, RG-262 à RG-264, RG-289).

use std::time::Duration;

use chrono::{DateTime, Utc};
use eframe::egui::{Align, Frame, Layout, Margin, Rect, Ui, UiBuilder};
use egui_phosphor::regular as icons;

use super::actions::Action;
use crate::ui::components::buttons::icon_button::Look;
use crate::{
    core::i18n::GapTexts,
    tools::trivy::{
        TrivyTool,
        domain::{
            results::report::Severity,
            scan_list::{Entry, EntryId, Project, list_search::ListSearch},
        },
        texts::Texts,
    },
    ui::components::buttons::icon_button,
};
use scan_row::Running;

mod found_text;
mod place_text;
mod project_title;
pub mod scan_row;
pub mod search_field;

/// RG-725 : entre deux fichiers seuls, puis autour d'un groupe.
const FILE_GAP: f32 = 8.0;
const GROUP_GAP: f32 = 16.0;
/// Au-dessus et au-dessous des lignes d'un groupe.
const GROUP_PADDING: Margin = Margin::symmetric(0, 4);
const GROUP_RADIUS: u8 = 10;
/// À gauche et à droite de l'icône d'un bouton.
const BUTTON_PADDING: f32 = 5.5;
/// RG-726 : tant que la souris n'est pas sur la ligne.
const BUTTONS_OPACITY: f32 = 0.75;

/// Ce que partagent tous les titres et toutes les lignes.
pub struct Context<'a> {
    pub texts: &'a Texts,
    pub search: Option<&'a ListSearch>,
    pub can_change: bool,
    pub has_unknown: bool,
    /// RG-291 : l'espace à préserver, cité par un échec.
    pub preserved: u64,
    pub now: DateTime<Utc>,
}

impl TrivyTool {
    /// Rien ne change dans la liste pendant un scan ou une suppression (RG-09, RG-280).
    pub(super) fn can_change_list(&self) -> bool {
        !self.is_busy() && self.cleaning.is_none() && self.question.is_none()
    }

    pub(super) fn show_project_list(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let Some(scans) = &self.scans else {
            ui.weak(&texts.empty_page);
            return;
        };
        let list = scans.list();
        if list.entries().is_empty() {
            let is_choosing = self.choice.is_some() || self.searching.is_some();
            if !self.is_on_network && !is_choosing {
                ui.weak(&texts.empty_page);
            }
            return;
        }
        let search = self.list_search.search();
        let groups = list.groups(search.as_ref());
        if groups.is_empty() {
            // RG-662
            ui.weak(&texts.no_file_matches);
            return;
        }
        // RG-558
        let mut results = list.entries().iter().flat_map(|entry| &entry.result);
        let has_unknown = results.any(|one| one.summary.count(Severity::Unknown) > 0);
        scan_row::show_titles(ui, texts, has_unknown);
        let now = Utc::now();
        refresh_ages(ui, list.entries(), now);
        ui.spacing_mut().item_spacing.y = 0.0;
        let context = Context {
            texts,
            search: search.as_ref(),
            can_change: self.can_change_list(),
            has_unknown,
            preserved: self.settings.free_space(),
            now,
        };
        let mut was_file = true;
        for (index, group) in groups.into_iter().enumerate() {
            // RG-725 : un fichier seul n'a pas de titre.
            let is_file = group.title.is_none() && !group.projects.iter().any(Project::has_title);
            ui.add_space(match index {
                0 => FILE_GAP / 2.0,
                _ if is_file && was_file => FILE_GAP,
                _ => GROUP_GAP,
            });
            was_file = is_file;
            let frame = Frame::new()
                .fill(ui.visuals().window_fill)
                .corner_radius(GROUP_RADIUS)
                .inner_margin(GROUP_PADDING);
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                if let Some(title) = &group.title {
                    let is_open = self.list_search.is_open(&list, &title.fold());
                    project_title::show(ui, &context, title, is_open, actions);
                    if !is_open {
                        return;
                    }
                }
                for project in &group.projects {
                    if project.has_title() {
                        let is_open = self.list_search.is_open(&list, &project.fold());
                        project_title::show(ui, &context, project, is_open, actions);
                        if !is_open {
                            continue;
                        }
                    }
                    for entry in &project.entries {
                        let running = self.running(entry.id);
                        scan_row::show(ui, &context, project, entry, running, actions);
                    }
                }
            });
        }
    }

    /// Où en est cette ligne dans la série en cours.
    fn running(&self, id: EntryId) -> Option<Running> {
        let followed = self.followed.as_ref().filter(|_| self.is_scanning)?;
        let rank = followed.ids.iter().position(|&other| other == id)?;
        let current = followed.live.current();
        match rank.cmp(&current) {
            std::cmp::Ordering::Less => None,
            std::cmp::Ordering::Equal => Some(Running::Now),
            std::cmp::Ordering::Greater => Some(Running::Waiting),
        }
    }
}

/// RG-306 : « il y a 5 min » reste vrai sans que je touche à la souris.
fn refresh_ages(ui: &Ui, entries: &[Entry], now: DateTime<Utc>) {
    if ui.input(|input| input.viewport().minimized == Some(true)) {
        return;
    }
    let results = entries.iter().filter_map(|entry| entry.result.as_ref());
    let changes = results.filter_map(|result| {
        GapTexts::age_changes_in(result.scanned_at.timestamp(), now.timestamp())
    });
    if let Some(next) = changes.min() {
        ui.ctx().request_repaint_after(Duration::from_secs(next));
    }
}

/// Où sont des boutons, et si la souris est sur leur ligne.
pub struct ButtonPlace {
    pub area: Rect,
    pub is_under_mouse: bool,
}

impl ButtonPlace {
    /// RG-726 : des boutons serrés, plus nets quand la souris est sur leur ligne.
    fn prepare(&self, ui: &mut Ui) -> Ui {
        let layout = Layout::left_to_right(Align::Center);
        let mut ui = ui.new_child(UiBuilder::new().max_rect(self.area).layout(layout));
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.spacing_mut().button_padding.x = BUTTON_PADDING;
        if !self.is_under_mouse {
            ui.multiply_opacity(BUTTONS_OPACITY);
        }
        ui
    }
}

/// Les trois boutons d'un projet ou d'une ligne (RG-268) : rescanner, mettre à jour, supprimer.
pub fn show_buttons(
    ui: &mut Ui,
    texts: &Texts,
    place: &ButtonPlace,
    name: &str,
    are_enabled: [bool; 3],
    wanted: [Action; 3],
    actions: &mut Vec<Action>,
) {
    let ui = &mut place.prepare(ui);
    let buttons = [
        (icons::ARROWS_CLOCKWISE, &texts.rescan, Look::Plain),
        (icons::DOWNLOAD_SIMPLE, &texts.update, Look::Plain),
        (icons::TRASH, &texts.common().delete, Look::ListRemoval),
    ];
    for (((icon, text, look), is_enabled), action) in
        buttons.into_iter().zip(are_enabled).zip(wanted)
    {
        if icon_button::styled(ui, icon, text, Some(name), is_enabled, look) {
            actions.push(action);
        }
    }
}
