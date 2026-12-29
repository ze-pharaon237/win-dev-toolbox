//! Le groupe « Trivy » de la page Réglages (F-62, RG-290).

use eframe::egui::Ui;

use crate::{
    tools::trivy::{
        TrivyTool,
        domain::{
            library_groups::FixScope,
            settings::{BaseUpdates, FREE_SPACES, GIGABYTE, MavenAccess},
        },
        texts::Texts,
    },
    ui::components::setting_row::choices,
};

impl TrivyTool {
    pub(in crate::tools::trivy) fn show_settings_group(&mut self, ui: &mut Ui, texts: &Texts) {
        // RG-291
        let sizes = FREE_SPACES.map(|size| (size, texts.size(u64::from(size) * GIGABYTE)));
        let sizes = sizes.iter().map(|(size, text)| (*size, text.as_str()));
        let (name, help) = (&texts.free_space_setting, &texts.free_space_setting_help);
        if let Some(size) = choices(ui, name, help, self.settings.free_space_gb, sizes) {
            self.settings.free_space_gb = size;
        }

        let moments = [
            (BaseUpdates::WithScan, &*texts.with_scan),
            (BaseUpdates::ByHand, &*texts.by_hand),
        ];
        let (name, help) = (&texts.base_updates, &texts.base_updates_help);
        if let Some(moment) = choices(ui, name, help, self.settings.base_updates, moments) {
            self.settings.base_updates = moment;
        }

        // RG-285
        let answers = [
            (MavenAccess::Ask, &*texts.ask),
            (MavenAccess::Allow, &*texts.allow),
            (MavenAccess::Never, &*texts.never),
        ];
        let (name, help) = (&texts.maven_access, &texts.maven_access_help);
        if let Some(answer) = choices(ui, name, help, self.settings.maven_access, answers) {
            self.settings.maven_access = answer;
        }

        let states = [(true, &*texts.included), (false, &*texts.ignored)];
        let (name, help) = (&texts.dev_dependencies, &texts.dev_dependencies_help);
        let current = self.settings.dev_dependencies;
        if let Some(is_included) = choices(ui, name, help, current, states) {
            self.settings.dev_dependencies = is_included;
        }

        // RG-298
        let name = &texts.gradle_test_dependencies;
        let help = &texts.gradle_test_dependencies_help;
        let current = self.settings.gradle_test_dependencies;
        if let Some(is_included) = choices(ui, name, help, current, states) {
            self.settings.gradle_test_dependencies = is_included;
        }

        // RG-309
        let scopes = [
            (FixScope::Visible, &*texts.fixes_visible),
            (FixScope::All, &*texts.fixes_all),
        ];
        let (name, help) = (&texts.proposed_version, &texts.proposed_version_help);
        let current = self.settings.proposed_version;
        if let Some(scope) = choices(ui, name, help, current, scopes) {
            self.settings.proposed_version = scope;
        }
    }
}
