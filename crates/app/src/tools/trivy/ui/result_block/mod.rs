//! Le résultat ouvert par un clic sur une ligne : son état, le filtre par gravité, puis le détail (RG-254,
//! RG-255, RG-270, RG-283, RG-284). Sa barre est dans `result_bar.rs`.

use std::{
    io,
    sync::{Arc, mpsc},
    thread,
};

use chrono::{DateTime, Utc};
use eframe::egui::{RichText, Ui};
use egui_phosphor::regular as icons;

use super::{actions::Action, questions::Question};
use crate::{
    tools::trivy::{
        TrivyTool,
        domain::{
            results::{report::Report, version::Ecosystem},
            scan::OldBase,
            scan_list::EntryId,
        },
        texts::Texts,
    },
    ui::components::{
        card,
        messages::message,
        state_badge::{self, Tone},
    },
};
use {
    export_dialog::{Export, Exported},
    library_list::LibraryList,
};

pub mod export_dialog;
pub mod library_list;
pub mod result_bar;
pub mod severity_filter;

pub struct OpenedResult {
    pub(super) id: EntryId,
    /// Le numéro du résultat gardé : un nouveau scan le change.
    number: u64,
    /// RG-515 : « dossier / module / fichier ».
    pub(super) folders: Vec<String>,
    pub(super) file: String,
    pub(super) tag: String,
    scanned_at: DateTime<Utc>,
    /// Proposé pour un export.
    file_name: String,
    old_bases: Vec<OldBase>,
    content: Content,
    libraries: LibraryList,
}

/// RG-07 : un gros résultat se lit hors du fil de l'interface.
enum Content {
    Reading(mpsc::Receiver<io::Result<Report>>),
    /// Partagé avec un export, qui s'écrit dans son propre thread.
    Read(Arc<Report>),
}

#[cfg(test)]
impl OpenedResult {
    pub fn is_read(&self) -> bool {
        self.report().is_some()
    }

    pub fn report(&self) -> Option<&Arc<Report>> {
        match &self.content {
            Content::Reading(_) => None,
            Content::Read(report) => Some(report),
        }
    }

    pub fn libraries(&self) -> &LibraryList {
        &self.libraries
    }
}

impl TrivyTool {
    /// RG-284 : le résultat ouvert avant est libéré.
    pub(super) fn open_result(&mut self, ui: &Ui, id: EntryId) {
        self.opened = None;
        self.exported = None;
        let Some(scans) = &self.scans else { return };
        let entry = scans.list().get(id).cloned();
        let Some((entry, result)) = entry.and_then(|entry| Some((entry.clone(), entry.result?)))
        else {
            return;
        };
        let (sender, receiver) = mpsc::channel();
        self.opened = Some(OpenedResult {
            id,
            number: result.number,
            folders: entry.folders(),
            file: entry.file_name(),
            tag: entry.tag.clone(),
            scanned_at: result.scanned_at,
            file_name: export_dialog::file_name(&entry.project_and_tag(), &entry.file_name()),
            old_bases: result.old_bases,
            content: Content::Reading(receiver),
            libraries: LibraryList::new(Ecosystem::of(entry.kind)),
        });
        let scans = Arc::clone(scans);
        let ctx = ui.ctx().clone();
        thread::spawn(move || {
            // Fermé entre-temps : personne n'attend plus la réponse.
            let _ = sender.send(scans.read_report(id));
            ctx.request_repaint();
        });
    }

    pub(in crate::tools::trivy) fn follow_opened(&mut self, ui: &Ui) {
        let (Some(opened), Some(scans)) = (&mut self.opened, &self.scans) else {
            return;
        };
        let id = opened.id;
        let number = {
            let list = scans.list();
            let result = list.get(id).and_then(|entry| entry.result.as_ref());
            result.map(|result| result.number)
        };
        match number {
            // Sa ligne a été supprimée.
            None => return self.opened = None,
            // Un nouveau scan l'a remplacé.
            Some(number) if number != opened.number => return self.open_result(ui, id),
            Some(_) => {}
        }
        if let Content::Reading(receiver) = &opened.content {
            match receiver.try_recv() {
                Err(mpsc::TryRecvError::Empty) => {}
                Ok(Ok(report)) => opened.content = Content::Read(Arc::new(report)),
                // RG-278 : sa ligne est maintenant « À rescanner ».
                Ok(Err(_)) | Err(mpsc::TryRecvError::Disconnected) => self.opened = None,
            }
        }
    }

    pub(super) fn show_opened_result(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let can_export = self.exporting.is_none() && self.picking.is_none();
        let can_change = self.can_change_list();
        let Some(opened) = &mut self.opened else {
            return;
        };
        let has_copy = self.scans.as_ref().is_some_and(|scans| {
            let list = scans.list();
            list.get(opened.id).is_some_and(|one| one.copy.is_some())
        });
        let scope = self.settings.proposed_version;
        let mut wants_export = false;
        card::bar(ui, |ui| {
            opened.show_title(ui, texts, can_change, has_copy, actions);
            if let Content::Read(report) = &opened.content
                && !report.vulnerabilities.is_empty()
            {
                let list = &mut opened.libraries;
                list.follow(ui, &report.vulnerabilities, scope);
                wants_export = result_bar::show_tools(ui, texts, report, list, can_export);
                // Une gravité cliquée ou une lettre tapée change ce qui suit.
                list.follow(ui, &report.vulnerabilities, scope);
            }
        });
        let Content::Read(report) = &opened.content else {
            ui.weak(&texts.reading);
            return;
        };
        show_state(ui, texts, report, &opened.old_bases);
        match &self.exported {
            None => {}
            Some(Exported::Done(name)) => {
                message::success(ui, &texts.exported.replace("{name}", name));
            }
            Some(Exported::Failed) => message::error(ui, &texts.export_failed),
        }
        if report.vulnerabilities.is_empty() {
            return;
        }
        let list = &mut opened.libraries;
        if wants_export {
            let export = Export {
                report: Arc::clone(report),
                shown: list.shown(),
                ecosystem: list.ecosystem(),
                name: opened.file_name.clone(),
                columns: self.settings.export_columns.clone(),
                separator: self.settings.export_separator,
            };
            actions.push(Action::Ask(Question::Export(export)));
        }
        // RG-555
        let age = texts.age(opened.scanned_at, Utc::now());
        let (shown, count) = (list.shown().len(), report.vulnerabilities.len());
        let text = texts.result_summary(shown, count, report.summary().fixable, &age);
        ui.label(RichText::new(text).weak().small());
        if !list.has_shown() {
            let is_hidden = list.hides_all(&report.summary());
            let text = if is_hidden {
                &texts.all_hidden
            } else {
                &texts.no_match
            };
            message::info(ui, text);
            return;
        }
        let copied = list.show(ui, texts, &report.vulnerabilities);
        if let Some(one) = copied.and_then(|place| report.vulnerabilities.get(place)) {
            actions.push(Action::CopyLink(one.link.clone()));
        }
    }
}

impl OpenedResult {
    pub(super) fn clear_search(&mut self, ui: &Ui) -> bool {
        self.libraries.clear_search(ui)
    }
}

/// Ce que le nombre de vulnérabilités ne dit pas, avec son explication.
fn show_state(ui: &mut Ui, texts: &Texts, report: &Report, old_bases: &[OldBase]) {
    let summary = report.summary();
    let is_incomplete = summary.is_incomplete();
    let is_clean = report.vulnerabilities.is_empty() && !is_incomplete;
    if !report.is_analyzed || is_clean || is_incomplete {
        ui.horizontal_wrapped(|ui| {
            if !report.is_analyzed {
                state_badge::show(ui, Tone::Warning, icons::QUESTION, &texts.not_analyzed);
            } else if is_clean {
                state_badge::show(ui, Tone::Good, icons::SHIELD_CHECK, &texts.clean);
            }
            if is_incomplete {
                let text = texts.incomplete(summary.missing());
                state_badge::show(ui, Tone::Warning, icons::WARNING, &text);
            }
        });
    }
    if !report.is_analyzed {
        message::warning(ui, &texts.not_analyzed_help);
    }
    if report.incomplete > 0 {
        message::warning(ui, &texts.incomplete_help);
    }
    if let Some(part) = report.skipped {
        message::warning(ui, texts.skipped(part.reason));
    }
    for &old in old_bases {
        message::warning(ui, &texts.old_base(old));
    }
}
