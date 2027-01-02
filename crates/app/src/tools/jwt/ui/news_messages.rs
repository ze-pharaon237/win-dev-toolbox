//! Ce que la session doit m'annoncer, en haut de la page : session retrouvée, page illisible,
//! enregistrement impossible (RG-124, RG-134, RG-135).

use eframe::egui::{Align, Layout, TextStyle, Ui};
use egui_phosphor::regular as icons;

use crate::{
    tools::jwt::{JwtTool, domain::pages::session::News, texts::Texts},
    ui::components::{buttons::icon_button, card, messages::message},
};

impl JwtTool {
    pub(super) fn show_news(&mut self, ui: &mut Ui, texts: &Texts) {
        let News {
            is_restored,
            set_aside,
            is_failing,
        } = self.session.news;
        if is_failing {
            message::error(ui, &texts.not_saved);
        }
        if set_aside > 0 {
            let text = texts.set_aside.replace("{count}", &set_aside.to_string());
            if closable(ui, texts, &text, message::warning) {
                self.session.news.set_aside = 0;
            }
        }
        if is_restored && closable(ui, texts, &texts.restored, message::info) {
            self.session.news.is_restored = false;
        }
    }
}

/// Un message, avec une croix en face de sa première ligne. Rend vrai si elle est cliquée.
fn closable(ui: &mut Ui, texts: &Texts, text: &str, show: fn(&mut Ui, &str)) -> bool {
    let line = |ui: &mut Ui| {
        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
            let is_clicked = icon_button::discreet(ui, icons::X, &texts.common().hide_message);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                // La première ligne est au milieu de la croix.
                let line = ui.text_style_height(&TextStyle::Body);
                ui.add_space((icon_button::HEIGHT - line) / 2.0);
                show(ui, text);
            });
            is_clicked
        })
        .inner
    };
    // RG-499
    card::bar(ui, |ui| ui.horizontal(line).inner)
}
