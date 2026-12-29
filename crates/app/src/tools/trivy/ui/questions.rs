//! Les questions de l'outil : dépôts Maven, premier téléchargement et nettoyage (RG-253, RG-285,
//! RG-287).

use eframe::egui::Ui;

use super::actions::Chosen;
use crate::{
    tools::trivy::{
        TrivyTool,
        domain::{bases::Base, settings::MavenAccess},
        texts::Texts,
    },
    ui::components::dialog,
};

#[derive(Clone, Debug)]
pub enum Question {
    Maven {
        chosen: Chosen,
        /// « Ne plus afficher »
        is_remembered: bool,
    },
    Download {
        chosen: Chosen,
        uses_maven: bool,
        bases: Vec<Base>,
    },
    Clean(Base),
}

impl TrivyTool {
    /// Échap, ou un clic en dehors, abandonne : rien n'est lancé ni supprimé.
    pub(in crate::tools::trivy) fn show_question(&mut self, ui: &Ui, texts: &Texts) {
        match self.question.take() {
            None => {}
            Some(Question::Maven {
                chosen,
                is_remembered,
            }) => self.ask_about_maven(ui, texts, chosen, is_remembered),
            Some(Question::Download {
                chosen,
                uses_maven,
                bases,
            }) => self.ask_to_download(ui, texts, chosen, uses_maven, bases),
            Some(Question::Clean(base)) => self.ask_to_clean(ui, texts, base),
        }
    }

    /// RG-285
    fn ask_about_maven(&mut self, ui: &Ui, texts: &Texts, chosen: Chosen, mut remembers: bool) {
        let buttons = [
            (Some(true), &*texts.allow),
            (Some(false), &*texts.scan_offline),
        ];
        let answer = dialog::show(ui.ctx(), &texts.maven_title, buttons, None, |ui| {
            ui.label(&texts.maven_text);
            ui.weak(&texts.maven_help);
            ui.checkbox(&mut remembers, &texts.do_not_show);
        });
        match answer {
            None => {
                self.question = Some(Question::Maven {
                    chosen,
                    is_remembered: remembers,
                });
            }
            Some(None) => {}
            Some(Some(uses_maven)) => {
                if remembers {
                    self.settings.maven_access = if uses_maven {
                        MavenAccess::Allow
                    } else {
                        MavenAccess::Never
                    };
                }
                self.prepare(ui, chosen, uses_maven);
            }
        }
    }

    /// RG-253
    fn ask_to_download(
        &mut self,
        ui: &Ui,
        texts: &Texts,
        chosen: Chosen,
        uses_maven: bool,
        bases: Vec<Base>,
    ) {
        let buttons = [(true, &*texts.download), (false, &*texts.cancel)];
        let answer = dialog::show(ui.ctx(), &texts.download_title, buttons, false, |ui| {
            for &base in &bases {
                ui.label(texts.base(base).0);
                ui.weak(texts.base_sizes(base));
            }
            ui.label(&texts.download_help);
        });
        match answer {
            None => {
                self.question = Some(Question::Download {
                    chosen,
                    uses_maven,
                    bases,
                });
            }
            Some(true) => self.scan(ui, chosen, uses_maven),
            Some(false) => {}
        }
    }

    /// RG-287 : avec la place libérée.
    fn ask_to_clean(&mut self, ui: &Ui, texts: &Texts, base: Base) {
        let title = match base {
            Base::Vulnerabilities => &texts.clean_up_vulnerabilities,
            Base::Java => &texts.clean_up_java,
        };
        let buttons = [(true, &*texts.remove), (false, &*texts.cancel)];
        let bytes = self.space.base(base).map_or(0, |base| base.bytes);
        let answer = dialog::show(ui.ctx(), title, buttons, false, |ui| {
            ui.label(texts.clean_up_help.replace("{size}", &texts.size(bytes)));
        });
        match answer {
            None => self.question = Some(Question::Clean(base)),
            Some(true) => self.clean(ui, base),
            Some(false) => {}
        }
    }
}
