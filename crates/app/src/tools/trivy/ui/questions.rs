//! Les questions de l'outil : dépôts Maven, premier téléchargement, suppressions et nettoyage (RG-253,
//! RG-268, RG-285, RG-287). Celle de l'export est dans `export_dialog.rs`.

use eframe::egui::Ui;

use super::{actions::Planned, result_block::export_dialog::Export};
use crate::ui::components::buttons::checkbox;
use crate::{
    tools::trivy::{
        TrivyTool,
        domain::{bases::Base, scan_list::EntryId, settings::MavenAccess},
        texts::Texts,
    },
    ui::components::dialogs::dialog,
};

#[derive(Clone, Debug)]
pub enum Question {
    Maven {
        files: Vec<Planned>,
        /// « Ne plus afficher »
        is_remembered: bool,
    },
    Download {
        files: Vec<Planned>,
        uses_maven: bool,
        bases: Vec<Base>,
    },
    /// RG-316, RG-317 : une base seule, encore valable ou absente.
    DownloadBase(Base),
    Clean(Base),
    Remove {
        removal: Removal,
        what: What,
    },
    /// RG-274
    Export(Export),
}

/// Ce qui disparaît de la liste. Jamais les fichiers d'origine (RG-268).
#[derive(Clone, Debug)]
pub enum Removal {
    /// Les lignes entières, copie et résultat compris.
    Lines(Vec<EntryId>),
    /// RG-287 : seulement les copies.
    Copies(Vec<EntryId>),
}

/// Ce que la question nomme.
#[derive(Clone, Debug)]
pub enum What {
    Project(String),
    /// RG-655
    Group(String),
    Everything,
    /// RG-661 : ce que montre la recherche.
    Shown,
    /// Les deux postes de l'espace occupé (RG-286).
    Copies,
    Results,
}

impl TrivyTool {
    /// Échap, ou un clic en dehors, abandonne : rien n'est lancé ni supprimé.
    pub(in crate::tools::trivy) fn show_question(&mut self, ui: &Ui, texts: &Texts) {
        match self.question.take() {
            None => {}
            Some(Question::Maven {
                files,
                is_remembered,
            }) => self.ask_about_maven(ui, texts, files, is_remembered),
            Some(Question::Download {
                files,
                uses_maven,
                bases,
            }) => self.ask_to_download(ui, texts, files, uses_maven, bases),
            Some(Question::DownloadBase(base)) => self.ask_about_base(ui, texts, base),
            Some(Question::Clean(base)) => self.ask_to_clean(ui, texts, base),
            Some(Question::Remove { removal, what }) => {
                self.ask_to_remove(ui, texts, removal, what);
            }
            Some(Question::Export(export)) => self.ask_to_export(ui, texts, export),
        }
    }

    /// RG-285
    fn ask_about_maven(
        &mut self,
        ui: &Ui,
        texts: &Texts,
        files: Vec<Planned>,
        mut remembers: bool,
    ) {
        let buttons = [
            (Some(true), &*texts.allow),
            (Some(false), &*texts.scan_offline),
        ];
        let answer = dialog::show(ui.ctx(), &texts.maven_title, buttons, None, |ui| {
            ui.label(&texts.maven_text);
            ui.weak(&texts.maven_help);
            checkbox::show(ui, &mut remembers, &texts.do_not_show);
        });
        match answer {
            None => {
                self.question = Some(Question::Maven {
                    files,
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
                self.prepare(ui, files, uses_maven);
            }
        }
    }

    /// RG-253
    fn ask_to_download(
        &mut self,
        ui: &Ui,
        texts: &Texts,
        files: Vec<Planned>,
        uses_maven: bool,
        bases: Vec<Base>,
    ) {
        let buttons = [(true, &*texts.download), (false, &*texts.common().cancel)];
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
                    files,
                    uses_maven,
                    bases,
                });
            }
            Some(true) => self.scan(ui, files, uses_maven),
            Some(false) => {}
        }
    }

    /// RG-316 : encore valable, elle sera peut-être identique. RG-317 : absente, avec les trois tailles.
    fn ask_about_base(&mut self, ui: &Ui, texts: &Texts, base: Base) {
        let installed = self.space.base(base);
        let title = match installed {
            Some(_) => &texts.still_valid_title,
            None => &texts.download_title,
        };
        let buttons = [(true, &*texts.download), (false, &*texts.common().cancel)];
        let answer = dialog::show(ui.ctx(), title, buttons, false, |ui| {
            ui.label(texts.base(base).0);
            if let Some(installed) = installed {
                ui.label(texts.still_valid(base, installed));
            } else {
                ui.weak(texts.base_sizes(base));
                ui.label(&texts.base_download_help);
            }
        });
        match answer {
            None => self.question = Some(Question::DownloadBase(base)),
            Some(true) => self.download_base(ui, base),
            Some(false) => {}
        }
    }

    /// RG-287 : avec la place libérée.
    fn ask_to_clean(&mut self, ui: &Ui, texts: &Texts, base: Base) {
        let title = match base {
            Base::Vulnerabilities => &texts.clean_up_vulnerabilities,
            Base::Java => &texts.clean_up_java,
        };
        let buttons = [
            (true, &*texts.common().delete),
            (false, &*texts.common().cancel),
        ];
        let bytes = self.space.base(base).map_or(0, |base| base.bytes);
        let answer = dialog::show_removal(ui.ctx(), title, buttons, false, |ui| {
            ui.label(texts.clean_up_help.replace("{size}", &texts.size(bytes)));
        });
        match answer {
            None => self.question = Some(Question::Clean(base)),
            Some(true) => self.clean(ui, base),
            Some(false) => {}
        }
    }

    /// RG-268, RG-287 : avec la place libérée.
    fn ask_to_remove(&mut self, ui: &Ui, texts: &Texts, removal: Removal, what: What) {
        let (title, help) = match &what {
            What::Project(name) => (
                texts.remove_project.replace("{name}", name),
                &texts.remove_help,
            ),
            What::Group(name) => (
                texts.remove_group.replace("{name}", name),
                &texts.remove_help,
            ),
            What::Everything => (texts.remove_everything.clone(), &texts.remove_help),
            What::Shown => (texts.remove_shown.clone(), &texts.remove_help),
            What::Copies => (texts.clean_up_copies.clone(), &texts.clean_up_copies_help),
            What::Results => (texts.clean_up_results.clone(), &texts.clean_up_results_help),
        };
        let bytes = self.freed_by(&removal);
        let buttons = [
            (true, &*texts.common().delete),
            (false, &*texts.common().cancel),
        ];
        let answer = dialog::show_removal(ui.ctx(), &title, buttons, false, |ui| {
            if let Removal::Lines(ids) = &removal {
                ui.label(texts.files(ids.len()));
            }
            ui.label(help.replace("{size}", &texts.size(bytes)));
        });
        match answer {
            None => self.question = Some(Question::Remove { removal, what }),
            Some(true) => self.remove(ui, &removal),
            Some(false) => {}
        }
    }

    fn freed_by(&self, removal: &Removal) -> u64 {
        let Some(scans) = &self.scans else { return 0 };
        let list = scans.list();
        let entries = |ids: &[EntryId]| {
            let ids = ids.to_vec();
            list.entries()
                .iter()
                .filter(move |entry| ids.contains(&entry.id))
        };
        match removal {
            Removal::Lines(ids) => entries(ids).map(|entry| entry.bytes()).sum(),
            Removal::Copies(ids) => entries(ids).map(|entry| entry.copy_bytes()).sum(),
        }
    }
}
