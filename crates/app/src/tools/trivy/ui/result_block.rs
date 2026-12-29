//! Le dernier résultat : son état, le nombre par gravité, puis la liste (RG-254, RG-255, RG-283).

use eframe::egui::{RichText, Ui};
use egui_phosphor::regular as icons;

use super::vulnerability_list;
use crate::{
    tools::trivy::{TrivyTool, domain::report::Severity, texts::Texts},
    ui::{
        components::{
            message,
            state_badge::{self, Tone},
        },
        style,
    },
};

impl TrivyTool {
    pub(super) fn show_result(&self, ui: &mut Ui, texts: &Texts) {
        let Some(shown) = &self.shown else { return };
        let report = &shown.success.report;
        ui.add_space(style::SECTION_SPACING / 2.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&shown.name).size(style::SECTION_TITLE_SIZE));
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
        for &old in &shown.success.old_bases {
            message::warning(ui, &texts.old_base(old));
        }
        if report.vulnerabilities.is_empty() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for severity in Severity::FROM_WORST {
                let count = report.count(severity);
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
}
