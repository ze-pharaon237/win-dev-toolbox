//! Le résultat ouvert par un clic sur une ligne : son état, le nombre par gravité, puis la liste (RG-254,
//! RG-255, RG-283, RG-284, RG-303).

use std::{
    io,
    sync::{Arc, mpsc},
    thread,
};

use eframe::egui::{Align, Button, Layout, RichText, Ui};
use egui_phosphor::regular as icons;

use super::{actions::Action, vulnerability_list};
use crate::{
    tools::trivy::{
        TrivyTool,
        domain::{
            report::{Report, Severity},
            scan::OldBase,
            scan_list::EntryId,
        },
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
    old_bases: Vec<OldBase>,
    content: Content,
}

/// RG-07 : un gros résultat se lit hors du fil de l'interface.
enum Content {
    Reading(mpsc::Receiver<io::Result<Report>>),
    Read(Report),
}

#[cfg(test)]
impl OpenedResult {
    pub fn is_read(&self) -> bool {
        matches!(self.content, Content::Read(_))
    }
}

impl TrivyTool {
    /// RG-284 : le résultat ouvert avant est libéré.
    pub(super) fn open_result(&mut self, ui: &Ui, id: EntryId) {
        self.opened = None;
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
            old_bases: result.old_bases,
            content: Content::Reading(receiver),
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
                Ok(Ok(report)) => opened.content = Content::Read(report),
                // RG-278 : sa ligne est maintenant « À rescanner ».
                Ok(Err(_)) | Err(mpsc::TryRecvError::Disconnected) => self.opened = None,
            }
        }
    }

    pub(super) fn show_opened_result(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let Some(opened) = &self.opened else { return };
        ui.add_space(style::SECTION_SPACING / 2.0);
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let button = Button::new(format!("{} {}", texts.escape, icons::X));
                if ui.add(button).clicked() {
                    actions.push(Action::CloseResult);
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let title = RichText::new(&opened.title).size(style::SECTION_TITLE_SIZE);
                    ui.add(eframe::egui::Label::new(title).truncate());
                });
            });
        });
        match &opened.content {
            Content::Reading(_) => {
                ui.weak(&texts.reading);
            }
            Content::Read(report) => show_report(ui, texts, report, &opened.old_bases),
        }
    }
}

fn show_report(ui: &mut Ui, texts: &Texts, report: &Report, old_bases: &[OldBase]) {
    let summary = report.summary();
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
    if report.vulnerabilities.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for severity in Severity::FROM_WORST {
            let count = summary.count(severity);
            let name = texts.severity_name(severity);
            let text = format!("{name} {count}");
            if count == 0 {
                ui.weak(text);
            } else {
                ui.label(vulnerability_list::colored(ui, severity, text));
            }
        }
    });
    vulnerability_list::show(ui, texts, &report.vulnerabilities);
}
