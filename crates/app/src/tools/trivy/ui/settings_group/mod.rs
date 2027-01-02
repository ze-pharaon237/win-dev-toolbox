//! Le groupe « Trivy » de la page Réglages (F-62, RG-290) : les réglages, puis les bases et l'espace
//! occupé (F-58, RG-280).

use eframe::egui::Ui;

use crate::{
    tools::trivy::{
        TRIVY_VERSION, TrivyTool,
        domain::{
            bases::Base,
            results::library_groups::FixScope,
            settings::{BaseUpdates, LEAST_FREE_SPACE, MOST_FREE_SPACE, MavenAccess},
        },
        texts::Texts,
    },
    ui::components::{
        number_picker::NumberPicker,
        settings::{
            setting_block, setting_card,
            setting_row::{choices, number, on_off, row},
        },
    },
};

pub mod base_row;

/// RG-710 : la place de « Bases et espace » dans `tabs`.
pub const BASE_TAB: usize = 1;

/// RG-705
pub fn tabs(texts: &'static Texts) -> Vec<&'static str> {
    vec![&texts.scan_tab, &texts.base_tab]
}

impl TrivyTool {
    /// RG-496 : un bloc par sujet.
    pub(in crate::tools::trivy) fn show_settings_group(
        &mut self,
        ui: &mut Ui,
        tab: usize,
        texts: &Texts,
    ) {
        if tab == BASE_TAB {
            self.show_bases_and_space(ui, texts);
            return;
        }
        setting_block::show(ui, &texts.scan_block, |ui| self.show_scan_rows(ui, texts));
        setting_block::show(ui, &texts.result_block, |ui| {
            self.show_result_rows(ui, texts);
        });
    }

    fn show_scan_rows(&mut self, ui: &mut Ui, texts: &Texts) {
        // RG-285
        let answers = [
            (MavenAccess::Ask, &*texts.common().ask),
            (MavenAccess::Allow, &*texts.allow),
            (MavenAccess::Never, &*texts.common().never),
        ];
        let (name, help) = (&texts.maven_access, &texts.maven_access_help);
        if let Some(answer) = choices(ui, name, help, self.settings.maven_access, answers) {
            self.settings.maven_access = answer;
        }

        let (name, help) = (&texts.dev_dependencies, &texts.dev_dependencies_help);
        let current = self.settings.dev_dependencies;
        if let Some(is_included) = on_off(ui, name, help, current) {
            self.settings.dev_dependencies = is_included;
        }

        // RG-298
        let name = &texts.gradle_test_dependencies;
        let help = &texts.gradle_test_dependencies_help;
        let current = self.settings.gradle_test_dependencies;
        if let Some(is_included) = on_off(ui, name, help, current) {
            self.settings.gradle_test_dependencies = is_included;
        }
    }

    fn show_result_rows(&mut self, ui: &mut Ui, texts: &Texts) {
        // RG-309
        let scopes = [
            (FixScope::Visible, &*texts.fixes_visible),
            (FixScope::All, &*texts.common().all),
        ];
        let (name, help) = (&texts.proposed_version, &texts.proposed_version_help);
        let current = self.settings.proposed_version;
        if let Some(scope) = choices(ui, name, help, current, scopes) {
            self.settings.proposed_version = scope;
        }

        // RG-67
        let (name, help) = (&texts.notifications, &texts.notifications_help);
        let current = self.settings.notifications;
        if let Some(is_enabled) = on_off(ui, name, help, current) {
            self.settings.notifications = is_enabled;
        }
    }

    fn show_base_updates_row(&mut self, ui: &mut Ui, texts: &Texts) {
        let moments = [
            (BaseUpdates::WithScan, &*texts.with_scan),
            (BaseUpdates::ByHand, &*texts.by_hand),
        ];
        let (name, help) = (&texts.base_updates, &texts.base_updates_help);
        if let Some(moment) = choices(ui, name, help, self.settings.base_updates, moments) {
            self.settings.base_updates = moment;
        }
    }

    fn show_free_space_row(&mut self, ui: &mut Ui, texts: &Texts) {
        // RG-291
        let picker = NumberPicker {
            value: self.settings.free_space_gb,
            limits: LEAST_FREE_SPACE..=MOST_FREE_SPACE,
            step: 1,
            units: [&texts.fields().gigabytes; 2],
            less: &texts.common().less,
            more: &texts.common().more,
        };
        let (name, help) = (&texts.free_space_setting, &texts.free_space_setting_help);
        if let Some(size) = number(ui, name, help, picker) {
            self.settings.free_space_gb = size;
        }
    }

    /// RG-280 : la version de Trivy, les bases, puis le même détail de l'espace que dans l'outil. Lu seulement
    /// quand cet onglet est affiché.
    fn show_bases_and_space(&mut self, ui: &mut Ui, texts: &Texts) {
        self.open_once();
        // À chaque arrivée sur l'onglet, les tailles et les dates sont relues.
        let frame = ui.ctx().cumulative_frame_nr();
        let last = self.settings_frame.replace(frame);
        if last.is_none_or(|last| frame > last + 1) {
            self.space.is_not_opened = false;
            self.measure_space();
        }

        let mut actions = Vec::new();
        setting_block::show(ui, &texts.base_block, |ui| {
            self.show_base_updates_row(ui, texts);
            setting_card::show(ui, |ui| {
                row(ui, &texts.trivy_version, &texts.trivy_version_help, |ui| {
                    ui.label(TRIVY_VERSION);
                });
                for base in Base::ALL {
                    self.show_base_row(ui, texts, base, &mut actions);
                }
                self.show_base_end(ui, texts);
            });
        });
        let show_space = |ui: &mut Ui| {
            self.show_free_space_row(ui, texts);
            setting_card::separate(ui);
            self.show_space_title(ui, texts);
            self.show_space_items(ui, texts, false, &mut actions);
        };
        setting_block::show(ui, &texts.space_block, |ui| {
            setting_card::show(ui, show_space);
        });
        for action in actions {
            self.act(ui, texts, action);
        }
        self.show_question(ui, texts);
    }
}
