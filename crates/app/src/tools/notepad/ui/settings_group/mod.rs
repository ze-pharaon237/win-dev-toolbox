//! Le groupe « Bloc-notes » de la page Réglages (F-75, RG-363, RG-369, RG-395, RG-397, RG-398, RG-450,
//! RG-459, RG-461, RG-496, RG-567, RG-747).

use eframe::egui::{Context, Ui};

use super::files::loading::DiskEnd;
use crate::{
    core::logger::Event,
    system::folder,
    tools::notepad::{
        NotepadTool,
        domain::{
            notes::trash::Kept,
            settings::{MemoryLimit, PinDelay, SizeLimit},
            shortcuts::HeldKey,
            text::block_height::BlockHeight,
        },
        texts::Texts,
    },
    ui::components::{
        number_picker::NumberPicker,
        settings::{
            setting_block, setting_card,
            setting_row::{choices, default_button, list, on_off, row},
        },
    },
};

mod style_tables;

/// Les places des onglets dans `tabs`. « Fichiers » est le dernier.
const WRITING_TAB: usize = 0;
const STYLES_TAB: usize = 1;

/// RG-705
pub fn tabs(texts: &'static Texts) -> Vec<&'static str> {
    vec![&texts.writing_tab, &texts.styles_tab, &texts.files_tab]
}

impl NotepadTool {
    /// RG-496 : un bloc par sujet.
    pub(in crate::tools::notepad) fn show_settings_group(
        &mut self,
        ui: &mut Ui,
        tab: usize,
        texts: &Texts,
    ) {
        match tab {
            WRITING_TAB => self.show_writing_tab(ui, texts),
            STYLES_TAB => self.show_styles_tab(ui, texts),
            _ => self.show_files_tab(ui, texts),
        }
    }

    fn show_writing_tab(&mut self, ui: &mut Ui, texts: &Texts) {
        setting_block::show(ui, &texts.common().typing_block, |ui| {
            let (name, help) = (&texts.converts, &texts.converts_help);
            if let Some(converts) = on_off(ui, name, help, self.settings.converts_markdown) {
                self.settings.converts_markdown = converts;
            }
        });
        setting_block::show(ui, &texts.keyboard_block, |ui| {
            setting_card::show(ui, |ui| self.show_keyboard_rows(ui, texts));
        });
    }

    fn show_styles_tab(&mut self, ui: &mut Ui, texts: &Texts) {
        setting_block::show(ui, &texts.styles_block, |ui| {
            ui.weak(&texts.styles_help);
            setting_card::show(ui, |ui| self.show_style_table(ui, texts));
        });
        setting_block::show(ui, &texts.titles_block, |ui| {
            ui.weak(&texts.titles_help);
            setting_card::show(ui, |ui| self.show_title_table(ui, texts));
        });
        setting_block::show(ui, &texts.code_blocks, |ui| {
            self.show_code_row(ui, texts);
        });
    }

    fn show_files_tab(&mut self, ui: &mut Ui, texts: &Texts) {
        self.measure_notes(ui.ctx());
        setting_block::show(ui, &texts.saving_block, |ui| {
            self.show_saving_rows(ui, texts);
        });
        setting_block::show(ui, &texts.encryption_block, |ui| {
            self.show_pin_row(ui, texts);
        });
        setting_block::show(ui, &texts.storage_block, |ui| {
            setting_card::show(ui, |ui| {
                self.show_trash_row(ui, texts);
                self.show_notes_folder(ui, texts);
            });
        });
        setting_block::show(ui, &texts.memory_block, |ui| {
            setting_card::show(ui, |ui| self.show_memory_rows(ui, texts));
            let (name, help) = (&texts.keeps_unsaved, &texts.keeps_unsaved_help);
            if let Some(keeps) = on_off(ui, name, help, self.settings.keeps_unsaved) {
                self.settings.keeps_unsaved = keeps;
            }
        });
    }

    fn show_saving_rows(&mut self, ui: &mut Ui, texts: &Texts) {
        // Un seul emprunt des réglages : deux de leurs champs sont modifiables à la fois.
        let settings = &mut *self.settings;
        for (name, help, value) in [
            (
                &texts.saves_notes,
                &texts.saves_notes_help,
                &mut settings.saves_notes,
            ),
            (
                &texts.saves_files,
                &texts.saves_files_help,
                &mut settings.saves_files,
            ),
        ] {
            if let Some(is_automatic) = on_off(ui, name, help, *value) {
                *value = is_automatic;
            }
        }
    }

    fn show_code_row(&mut self, ui: &mut Ui, texts: &Texts) {
        let settings = &mut self.settings;
        let current = settings.short_block;
        let common = texts.common();
        let (name, help) = (&texts.short_block, &texts.short_block_help);
        row(ui, name, help, |ui| {
            // De droite à gauche.
            let is_default = current == BlockHeight::default();
            if default_button(ui, &common.by_default, name, is_default) {
                settings.short_block = BlockHeight::default();
            }
            let picker = NumberPicker {
                value: u32::try_from(current.lines()).unwrap_or(u32::MAX),
                limits: BlockHeight::LIMITS,
                step: 1,
                units: [&texts.line_unit, &texts.lines_unit],
                less: &common.less,
                more: &common.more,
            };
            if let Some(lines) = picker.show(ui, name) {
                settings.short_block = BlockHeight::new(lines);
            }
        });
    }

    fn show_keyboard_rows(&mut self, ui: &mut Ui, texts: &Texts) {
        let settings = &mut self.settings;
        let keys = |off| {
            HeldKey::ALL.map(|key| match key {
                HeldKey::Alt => (key, &*texts.alt),
                HeldKey::Ctrl => (key, &*texts.ctrl),
                HeldKey::Off => (key, off),
            })
        };
        let (name, help) = (&texts.shortcut_key, &texts.shortcut_key_help);
        let shortcut_keys = keys(&*texts.shortcuts_off);
        if let Some(key) = choices(ui, name, help, settings.shortcut_key, shortcut_keys) {
            settings.shortcut_key = key;
        }
        let (name, help) = (&texts.move_key, &texts.move_key_help);
        if let Some(key) = choices(ui, name, help, settings.move_key, keys(&texts.move_off)) {
            settings.move_key = key;
        }
    }

    fn show_memory_rows(&mut self, ui: &mut Ui, texts: &Texts) {
        let settings = &mut self.settings;
        let limits = SizeLimit::ALL.map(|limit| (limit, texts.limit_name(limit)));
        let limits = limits.iter().map(|(limit, name)| (*limit, &**name));
        let (name, help) = (&texts.size_limit, &texts.size_limit_help);
        if let Some(limit) = choices(
            ui,
            name,
            help,
            settings.size_limit,
            limits.collect::<Vec<_>>(),
        ) {
            settings.size_limit = limit;
        }

        let limits = MemoryLimit::ALL.map(|limit| (limit, texts.memory_name(limit)));
        let limits = limits.iter().map(|(limit, name)| (*limit, &**name));
        let (name, help) = (&texts.memory_limit, &texts.memory_limit_help);
        if let Some(limit) = choices(
            ui,
            name,
            help,
            settings.memory_limit,
            limits.collect::<Vec<_>>(),
        ) {
            settings.memory_limit = limit;
        }
    }

    fn show_pin_row(&mut self, ui: &mut Ui, texts: &Texts) {
        let delays = PinDelay::ALL.map(|delay| (delay, texts.delay_name(delay)));
        let current = self.settings.pin_delay;
        let shown = texts.delay_name(current);
        let (name, help) = (&texts.pin_delay, &texts.pin_delay_help);
        if let Some(delay) = list(ui, name, help, (current, &shown), &delays) {
            self.settings.pin_delay = delay;
        }
    }

    fn show_trash_row(&mut self, ui: &mut Ui, texts: &Texts) {
        let settings = &mut self.settings;
        let kept = Kept::ALL.map(|kept| (kept, texts.kept_name(kept)));
        let kept = kept.iter().map(|(kept, name)| (*kept, &**name));
        let (name, help) = (&texts.trash_kept, &texts.trash_kept_help);
        if let Some(kept) = choices(
            ui,
            name,
            help,
            settings.trash_kept,
            kept.collect::<Vec<_>>(),
        ) {
            settings.trash_kept = kept;
        }
    }

    /// RG-41 : sans dossier modifiable, il n'y a rien à ouvrir.
    fn show_notes_folder(&self, ui: &mut Ui, texts: &Texts) {
        let Some(files) = &self.files else { return };
        let help = texts.notes_in_folder(self.measured);
        row(ui, &texts.notes_folder, &help, |ui| {
            if ui.button(&texts.open_folder).clicked()
                && let Err(error) = folder::open(files.folder())
            {
                self.logger.write(Event::FolderNotOpened(error.kind()));
            }
        });
    }

    /// À chaque arrivée sur l'onglet « Fichiers », dans le thread de l'outil (RG-360).
    fn measure_notes(&mut self, ctx: &Context) {
        let frame = ctx.cumulative_frame_nr();
        let last = std::mem::replace(&mut self.settings_frame, frame);
        if last + 1 < frame || last == 0 {
            self.queue(ctx, |files| {
                let (count, size) = files.measure();
                DiskEnd::Measured(count, size)
            });
        }
    }
}
