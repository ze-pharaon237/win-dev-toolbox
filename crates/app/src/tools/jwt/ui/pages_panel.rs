//! Le panneau des pages, à gauche (RG-116, RG-117, RG-137).

use eframe::egui::{
    Align, Button, Context, Frame, Layout, Margin, Rect, ScrollArea, Ui, UiBuilder, WidgetInfo,
    accesskit::Role,
};
use egui_phosphor::regular as icons;

use super::{confirmation::Confirmation, page_row, page_row::Renaming};
use crate::{
    tools::jwt::{JwtTool, domain::page_list::PageId, texts::Texts},
    ui::{components::icon_button, style},
};

const PADDING: Margin = Margin::same(8);

/// Ce que je peux faire d'une page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageAction {
    New,
    Open(PageId),
    StartRenaming(PageId),
    Rename(PageId, String),
    CancelRenaming,
    Duplicate(PageId),
    Pin(PageId, bool),
    Delete(PageId),
    TogglePanel,
}

impl JwtTool {
    pub(super) fn show_pages_panel(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        now: i64,
        actions: &mut Vec<PageAction>,
    ) {
        ui.scope_builder(UiBuilder::new().max_rect(area).id_salt("pages"), |ui| {
            Frame::new()
                .fill(ui.visuals().window_fill)
                .stroke(ui.visuals().window_stroke)
                .corner_radius(style::CARD_RADIUS)
                .inner_margin(PADDING)
                .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let icon = icons::CARET_DOUBLE_LEFT;
                            if icon_button::discreet(ui, icon, &texts.hide_pages) {
                                actions.push(PageAction::TogglePanel);
                            }
                            let text = format!("{} {}", icons::PLUS, texts.new_page);
                            let size = [ui.available_width(), ui.spacing().interact_size.y];
                            let button = ui.add_sized(size, Button::new(text).truncate());
                            // Un lecteur d'écran ne lit pas l'icône.
                            button.widget_info(|| {
                                WidgetInfo::labeled(Role::Button, true, &texts.new_page)
                            });
                            if button.clicked() {
                                actions.push(PageAction::New);
                            }
                        });
                    });
                    ScrollArea::vertical()
                        .id_salt("pages_list")
                        .auto_shrink(false)
                        .min_scrolled_height(0.0)
                        .show(ui, |ui| self.show_rows_of_pages(ui, texts, now, actions));
                });
        });
    }

    fn show_rows_of_pages(
        &mut self,
        ui: &mut Ui,
        texts: &Texts,
        now: i64,
        actions: &mut Vec<PageAction>,
    ) {
        ui.spacing_mut().item_spacing.y = 4.0;
        // RG-41 : sans dossier modifiable, une épingle ne servirait à rien.
        let can_pin = self.session.has_files();
        for entry in self.session.list.iter() {
            let renaming = self
                .renaming
                .as_mut()
                .filter(|renaming| renaming.id == entry.id);
            if let Some(renaming) = renaming {
                page_row::show_renaming(ui, renaming, texts, actions);
            } else {
                let is_current = entry.id == self.session.list.current;
                page_row::show(ui, entry, is_current, can_pin, texts, now, actions);
            }
        }
    }

    pub(in crate::tools::jwt) fn act_on_pages(
        &mut self,
        ctx: &Context,
        action: PageAction,
        texts: &Texts,
    ) {
        match action {
            PageAction::New => {
                self.close_page(ctx);
                self.add_page(texts);
            }
            // La page affichée se ferme quand la suivante s'ouvre.
            PageAction::Open(id) => self.session.list.current = id,
            PageAction::StartRenaming(id) => {
                let name = self.session.list.get(id).map(|entry| entry.name.clone());
                self.renaming = name.map(|name| Renaming::new(id, name));
            }
            PageAction::CancelRenaming => self.renaming = None,
            PageAction::Rename(id, name) => {
                self.renaming = None;
                if self.opened == Some(id) {
                    if let Some(entry) = self.session.list.get_mut(id) {
                        entry.name = name;
                    }
                    self.save_page();
                } else {
                    self.session.rename(&mut self.worker, id, name);
                }
            }
            PageAction::Duplicate(id) => {
                let Some(entry) = self.session.list.get(id) else {
                    return;
                };
                let name = texts.page_copy.replace("{name}", &entry.name);
                // La copie part de ce qui est enregistré.
                self.close_page(ctx);
                let keeps_all = self.keeps_all();
                self.session
                    .duplicate(&mut self.worker, id, name, keeps_all);
            }
            PageAction::Pin(id, is_pinned) => {
                if self.opened == Some(id) {
                    self.session.list.set_pinned(id, is_pinned);
                    self.save_page();
                } else {
                    self.session.pin(&mut self.worker, id, is_pinned);
                }
            }
            PageAction::Delete(id) => {
                let entry = self.session.list.get(id);
                if entry.is_some_and(|entry| entry.is_pinned) {
                    self.confirmation = Some(Confirmation::DeletePage(id));
                } else {
                    self.delete_page(ctx, id);
                }
            }
            PageAction::TogglePanel => {
                self.settings.is_panel_open = !self.settings.is_panel_open;
            }
        }
        // Tout de suite à l'écran, sans attendre la souris.
        ctx.request_repaint();
    }

    pub(super) fn delete_page(&mut self, ctx: &Context, id: PageId) {
        if self.opened == Some(id) {
            // Rien n'est enregistré : la page disparaît.
            self.empty_page(ctx);
            self.opened = None;
        }
        self.stash.remove(&id);
        self.session.remove(&mut self.worker, id);
    }
}
