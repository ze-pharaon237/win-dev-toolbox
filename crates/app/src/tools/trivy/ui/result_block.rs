//! Le résultat ouvert par un clic sur une ligne : son état, le filtre par gravité, puis le détail (RG-254,
//! RG-255, RG-270, RG-283, RG-284).

use std::{
    io,
    sync::{Arc, mpsc},
    thread,
};

use eframe::egui::{Align, Button, Label, Layout, RichText, Ui};
use egui_phosphor::regular as icons;

use super::{
    actions::Action,
    export_dialog::{self, Export, Exported},
    library_list::LibraryList,
    questions::Question,
    severity_filter,
};
use crate::{
    tools::trivy::{
        TrivyTool,
        domain::{report::Report, scan::OldBase, scan_list::EntryId, version::Ecosystem},
        texts::Texts,
    },
    ui::{
        components::{
            message,
            state_badge::{self, Tone},
        },
        style,
    },
};

pub struct OpenedResult {
    id: EntryId,
    /// Le numéro du résultat gardé : un nouveau scan le change.
    number: u64,
    title: String,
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
            title: format!("{} · {}", entry.project_and_tag(), entry.file_name()),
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
        let Some(opened) = &mut self.opened else {
            return;
        };
        ui.add_space(style::SECTION_SPACING / 2.0);
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let button = Button::new(format!("{} {}", texts.escape, icons::X));
                if ui.add(button).clicked() {
                    actions.push(Action::CloseResult);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let title = RichText::new(&opened.title).size(style::SECTION_TITLE_SIZE);
                    ui.add(Label::new(title).truncate());
                });
            });
        });
        match &opened.content {
            Content::Reading(_) => {
                ui.weak(&texts.reading);
            }
            Content::Read(report) => {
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
                list.follow(&report.vulnerabilities, self.settings.proposed_version);
                if show_tools(ui, texts, report, list, can_export) {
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
                severity_filter::show_help(ui, texts, self.settings.proposed_version);
                if !list.has_shown() {
                    message::info(ui, &texts.all_hidden);
                    return;
                }
                let copied = list.show(ui, texts, &report.vulnerabilities);
                if let Some(one) = copied.and_then(|place| report.vulnerabilities.get(place)) {
                    actions.push(Action::CopyLink(one.link.clone()));
                }
            }
        }
    }
}

fn show_state(ui: &mut Ui, texts: &Texts, report: &Report, old_bases: &[OldBase]) {
    ui.horizontal_wrapped(|ui| {
        let count = report.vulnerabilities.len();
        if !report.is_analyzed {
            let icon = icons::QUESTION;
            state_badge::show(ui, Tone::Warning, icon, &texts.not_analyzed);
        } else if count > 0 {
            let text = texts.found(count);
            state_badge::show(ui, Tone::Bad, icons::SHIELD_WARNING, &text);
        } else if report.incomplete == 0 {
            state_badge::show(ui, Tone::Good, icons::SHIELD_CHECK, &texts.clean);
        }
        if report.incomplete > 0 {
            let text = texts.incomplete(report.incomplete);
            state_badge::show(ui, Tone::Warning, icons::WARNING, &text);
        }
    });
    if !report.is_analyzed {
        message::warning(ui, &texts.not_analyzed_help);
    }
    if report.incomplete > 0 {
        message::warning(ui, &texts.incomplete_help);
    }
    for &old in old_bases {
        message::warning(ui, &texts.old_base(old));
    }
}

/// Le filtre à gauche, les boutons à droite. Rend vrai si l'export est demandé.
fn show_tools(
    ui: &mut Ui,
    texts: &Texts,
    report: &Report,
    list: &mut LibraryList,
    can_export: bool,
) -> bool {
    let mut is_asked = false;
    let has_shown = list.has_shown();
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let export = Button::new(format!("{} {}", icons::EXPORT, texts.export_csv));
            is_asked = ui.add_enabled(can_export && has_shown, export).clicked();
            let are_folded = has_shown && list.are_all_folded();
            let text = if are_folded {
                &texts.unfold_all
            } else {
                &texts.fold_all
            };
            if ui.add_enabled(has_shown, Button::new(text)).clicked() {
                list.fold_all(ui, !are_folded);
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let clicked = severity_filter::show(ui, texts, &report.summary(), &list.filter);
                if let Some(severity) = clicked {
                    list.toggle(ui, severity);
                    // Tout de suite, pour que le reste de la page suive le filtre.
                    ui.ctx().request_repaint();
                }
            });
        });
    });
    is_asked
}
