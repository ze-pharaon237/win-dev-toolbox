//! Le scan ou la base en cours : l'étape, le temps écoulé, l'avancement et « Annuler » (RG-250, RG-256).

use eframe::egui::{Align, Frame, Label, Layout, Margin, ProgressBar, Ui};
use egui_phosphor::regular as icons;

use crate::{
    tools::trivy::{
        TrivyTool,
        texts::Texts,
        ui::{actions::Action, scan_follow::REFRESH},
    },
    ui::style,
};

const PADDING: Margin = Margin::symmetric(16, 12);
const BAR_HEIGHT: f32 = 6.0;

impl TrivyTool {
    pub(in crate::tools::trivy::ui) fn show_progress(
        &self,
        ui: &mut Ui,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let Some(scan) = &self.followed else { return };
        ui.ctx().request_repaint_after(REFRESH);
        let now = scan.live.progress.snapshot();
        // RG-249 : le rang du fichier, puis son nom.
        let current = scan.live.current();
        let rank = texts.rank(current + 1, scan.ids.len());
        let name = {
            let list = self.scans.as_ref().map(|scans| scans.list());
            let id = scan.ids.get(current).copied();
            let entry = list.as_ref().zip(id).and_then(|(list, id)| list.get(id));
            entry.map(|entry| entry.file_name()).unwrap_or_default()
        };
        let frame = Frame::new()
            .fill(ui.visuals().window_fill)
            .stroke(ui.visuals().window_stroke)
            .corner_radius(style::CARD_RADIUS)
            .inner_margin(PADDING);
        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                // Fixe : une icône animée redessinerait la fenêtre sans arrêt. Le temps écoulé suffit.
                ui.weak(icons::HOURGLASS);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button(&texts.common().cancel).clicked() {
                        actions.push(Action::Cancel);
                    }
                    if let Some(received) = now.received {
                        ui.weak(texts.received_sizes(received));
                    }
                    // Le nom vient en dernier : trop long, c'est lui qui est coupé, jamais l'étape.
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let (stage, elapsed) =
                            (texts.stage(now.stage), Texts::elapsed(now.elapsed));
                        let mut text = format!("{rank}{stage} · {elapsed}");
                        // Une base téléchargée seule n'a pas de fichier (RG-318).
                        if !name.is_empty() {
                            text += &format!(" · {name}");
                        }
                        ui.add(Label::new(text).truncate());
                    });
                });
            });
            if let Some(received) = now.received {
                let part = received.bytes as f32 / received.total.max(1) as f32;
                ui.add(ProgressBar::new(part).desired_height(BAR_HEIGHT));
            }
        });
    }
}
