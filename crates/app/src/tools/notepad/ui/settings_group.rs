//! Le groupe « Bloc-notes » de la page Réglages (F-75, RG-363, RG-369, RG-395, RG-397, RG-398, RG-434,
//! RG-450, RG-459, RG-461, RG-496, RG-567).

use eframe::egui::{ComboBox, Context, Ui, WidgetInfo, accesskit::Role};

use super::{files::loading::DiskEnd, formatting_bar::formatted};
use crate::ui::components::{buttons::checkbox, dropdown};
use crate::{
    core::logger::Event,
    system::folder,
    tools::notepad::{
        NotepadTool,
        domain::{
            notes::trash::Kept,
            settings::{MemoryLimit, PinDelay, SizeLimit},
            shortcuts::HeldKey,
            text::{
                block_height::BlockHeight,
                style::{Size, Style},
            },
        },
        texts::Texts,
    },
    ui::components::settings::{
        setting_block,
        setting_row::{choices, list, row, styled_row},
    },
};

/// Celle de la liste des tailles.
const SIZE_WIDTH: f32 = 80.0;

impl NotepadTool {
    /// RG-496 : un bloc par sujet.
    pub(in crate::tools::notepad) fn show_settings_group(&mut self, ui: &mut Ui, texts: &Texts) {
        self.measure_notes(ui.ctx());
        setting_block::show(ui, &texts.saving_block, |ui| {
            self.show_saving_rows(ui, texts)
        });
        setting_block::show(ui, &texts.writing_block, |ui| {
            self.show_writing_rows(ui, texts);
        });
        setting_block::show(ui, &texts.styles_block, |ui| {
            self.show_style_rows(ui, texts);
        });
        setting_block::show(ui, &texts.titles_block, |ui| {
            self.show_title_rows(ui, texts);
        });
        setting_block::show(ui, &texts.keyboard_block, |ui| {
            self.show_keyboard_rows(ui, texts);
        });
        setting_block::show(ui, &texts.memory_block, |ui| {
            self.show_memory_rows(ui, texts)
        });
        setting_block::show(ui, &texts.encryption_block, |ui| {
            self.show_pin_row(ui, texts);
        });
        setting_block::show(ui, &texts.storage_block, |ui| {
            self.show_trash_row(ui, texts);
            self.show_notes_folder(ui, texts);
        });
    }

    fn show_saving_rows(&mut self, ui: &mut Ui, texts: &Texts) {
        // Un seul emprunt des réglages : deux de leurs champs sont modifiables à la fois.
        let settings = &mut *self.settings;
        let states = [(true, &*texts.common().yes), (false, &*texts.common().no)];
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
            if let Some(is_automatic) = choices(ui, name, help, *value, states) {
                *value = is_automatic;
            }
        }
    }

    fn show_writing_rows(&mut self, ui: &mut Ui, texts: &Texts) {
        let settings = &mut self.settings;
        let states = [(true, &*texts.common().yes), (false, &*texts.common().no)];
        let (name, help) = (&texts.converts, &texts.converts_help);
        if let Some(converts) = choices(ui, name, help, settings.converts_markdown, states) {
            settings.converts_markdown = converts;
        }

        let blocks = BlockHeight::ALL.map(|height| (height, texts.block_height_name(height)));
        let blocks = blocks.iter().map(|(block, name)| (*block, &**name));
        let (name, help) = (&texts.short_block, &texts.short_block_help);
        if let Some(block) = choices(
            ui,
            name,
            help,
            settings.short_block,
            blocks.collect::<Vec<_>>(),
        ) {
            settings.short_block = block;
        }
    }

    /// RG-677
    fn show_style_rows(&mut self, ui: &mut Ui, texts: &Texts) {
        ui.weak(&texts.styles_help);
        let styles = &mut self.settings.default_styles;
        for (name, style) in [
            (&texts.accordion, &mut styles.accordion),
            (&texts.day_accordion, &mut styles.day),
            (&texts.quote, &mut styles.quote),
        ] {
            let shown = formatted(ui, name, style.style());
            styled_row(ui, shown.into(), "", |ui| {
                // De droite à gauche.
                checkbox::show(ui, &mut style.strike, &texts.strike);
                checkbox::show(ui, &mut style.underline, &texts.underline);
                checkbox::show(ui, &mut style.italic, &texts.italic);
                checkbox::show(ui, &mut style.bold, &texts.bold);
                let list = ComboBox::from_id_salt(name)
                    .width(SIZE_WIDTH)
                    .selected_text(texts.size_name(style.size));
                let list = dropdown::show(ui, list, |ui| {
                    for size in Size::ALL {
                        ui.selectable_value(&mut style.size, size, texts.size_name(size));
                    }
                });
                let info = || WidgetInfo::labeled(Role::ComboBox, true, name);
                list.response.widget_info(info);
            });
        }
    }

    /// RG-690
    fn show_title_rows(&mut self, ui: &mut Ui, texts: &Texts) {
        ui.weak(&texts.titles_help);
        let looks = self.settings.titles.all_mut();
        for (size, look) in Size::TITLES.into_iter().zip(looks) {
            let style = Style {
                size,
                bold: look.bold,
                ..Style::default()
            };
            let shown = formatted(ui, texts.size_name(size), style);
            styled_row(ui, shown.into(), "", |ui| {
                checkbox::show(ui, &mut look.bar, &texts.title_bar);
                checkbox::show(ui, &mut look.bold, &texts.bold);
            });
        }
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
        let states = [(true, &*texts.common().yes), (false, &*texts.common().no)];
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
        let (name, help) = (&texts.keeps_unsaved, &texts.keeps_unsaved_help);
        if let Some(keeps) = choices(ui, name, help, settings.keeps_unsaved, states) {
            settings.keeps_unsaved = keeps;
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

    /// À chaque arrivée sur la page Réglages, dans le thread de l'outil (RG-360).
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
