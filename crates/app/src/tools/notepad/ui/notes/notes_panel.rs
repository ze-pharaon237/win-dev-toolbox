//! Le panneau de gauche : « Rechercher partout », les notes ouvertes, toutes les notes, puis la corbeille
//! (RG-365, RG-414, RG-574 à RG-580).

use std::time::Duration;

use chrono::Local;
use eframe::egui::{
    Align, Align2, Button, CursorIcon, FontId, Id, Layout, Pos2, Rect, ScrollArea, Sense,
    TextStyle, Ui, UiBuilder, WidgetInfo, accesskit::Role, pos2, style::ScrollAnimation, vec2,
};
use egui_phosphor::regular as icons;

use super::{
    note_actions::NoteAction,
    note_menu::NoteMenu,
    note_row::{self, NoteRow},
    renaming::Renaming,
};
use crate::{
    core::i18n::GapTexts,
    tools::notepad::{
        NotepadTool,
        domain::{
            notes::{
                note_index::NoteId,
                note_list::{Group, NoteList},
            },
            search::MOST,
        },
        texts::Texts,
        ui::{
            actions::Action, color_icons, encryption::locked_note, formatting_bar::LEAST_BUTTON,
            search::search_everywhere::Match, top_bar::TopBar,
        },
    },
    ui::{
        components::splitter::{self, Direction, Splitter},
        style,
    },
};

const GROUP_HEIGHT: f32 = 24.0;
/// Au-dessus du titre d'un groupe : les deux se distinguent d'un coup d'œil.
const GROUP_GAP: f32 = 8.0;
const COUNT_SIZE: f32 = 11.0;
const ROW_GAP: f32 = 4.0;
/// Le plus étroit : le panneau, puis la note et sa barre.
const MINIMUMS: [f32; 2] = [150.0, 400.0];
/// En points.
const DEFAULT_WIDTH: f32 = 212.0;
/// En dessous, l'âge d'une note reste « à l'instant » : la liste ne change pas chaque seconde.
const RECENT: i64 = 60;
/// RG-578 : une note tirée à cette distance du bord fait défiler la liste, à cette vitesse par seconde.
const SCROLL_EDGE: f32 = 24.0;
const SCROLL_SPEED: f32 = 400.0;

/// `size` : retenue d'une ouverture à l'autre, en points.
pub fn notes_splitter(size: Option<u16>) -> Splitter {
    Splitter::new(Direction::Columns, 0.0)
        .in_points(DEFAULT_WIDTH)
        .with_minimums(MINIMUMS)
        .with_size(size)
}

/// Le panneau et la barre du haut, tels qu'ils sont à l'écran.
pub struct PanelState {
    pub splitter: Splitter,
    /// RG-350
    pub is_hidden: bool,
    pub is_trash_shown: bool,
    /// RG-574 : dans l'ordre de `Group::BOTH`.
    pub is_folded: [bool; 2],
    /// RG-576 : où est la note affichée, dans cette image.
    pub shown_place: Option<Rect>,
    pub top_bar: TopBar,
    pub renaming: Option<Renaming>,
}

impl Default for PanelState {
    fn default() -> Self {
        Self {
            splitter: notes_splitter(None),
            is_hidden: false,
            is_trash_shown: false,
            is_folded: [false; 2],
            shown_place: None,
            top_bar: TopBar::default(),
            renaming: None,
        }
    }
}

enum Row {
    /// RG-574 : le groupe, et son nombre de notes.
    Title(Group, usize),
    Note(Group, NoteId, Match),
}

/// RG-578 : une note en train d'être tirée.
struct Dragged {
    group: Group,
    id: NoteId,
    from: usize,
    pointer: Pos2,
}

impl Dragged {
    /// Elle prend la place d'une voisine dès que la souris en passe le milieu. `middles` : celui de chaque
    /// note du groupe.
    fn rank(&self, middles: &[f32]) -> usize {
        let y = self.pointer.y;
        let before = middles[..self.from].iter().filter(|middle| y < **middle);
        let after = middles[self.from + 1..]
            .iter()
            .filter(|middle| y > **middle);
        self.from + after.count() - before.count()
    }

    fn follow(&self, ui: &Ui, list: &NoteList, middles: &[f32], actions: &mut Vec<Action>) {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        let to = list.allowed_rank(self.group, self.id, self.rank(middles));
        if to != self.from {
            let action = NoteAction::Move(self.group, self.id, to);
            actions.push(Action::Notes(action));
        }
        let shown = ui.clip_rect();
        let direction = if self.pointer.y < shown.top() + SCROLL_EDGE {
            1.0
        } else if self.pointer.y > shown.bottom() - SCROLL_EDGE {
            -1.0
        } else {
            return;
        };
        let step = SCROLL_SPEED * ui.input(|input| input.stable_dt.min(0.1));
        ui.scroll_with_delta_animation(vec2(0.0, direction * step), ScrollAnimation::none());
        ui.ctx().request_repaint();
    }
}

/// RG-574 : le titre d'un groupe. Rend vrai si on a cliqué.
fn show_group(ui: &mut Ui, name: &str, count: usize, is_folded: bool) -> bool {
    ui.add_space(GROUP_GAP);
    let size = vec2(ui.available_width(), GROUP_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, !is_folded, name));
    let visuals = ui.visuals();
    let color = if response.hovered() {
        visuals.strong_text_color()
    } else {
        visuals.weak_text_color()
    };
    let icon = if is_folded {
        icons::CARET_RIGHT
    } else {
        icons::CARET_DOWN
    };
    let font = TextStyle::Small.resolve(ui.style());
    let painter = ui.painter();
    let left = rect.left_center() + vec2(2.0, 0.0);
    let icon = painter.text(left, Align2::LEFT_CENTER, icon, font.clone(), color);
    let bold = FontId::new(font.size, style::bold());
    let at = icon.right_center() + vec2(4.0, 0.0);
    painter.text(at, Align2::LEFT_CENTER, name, bold, color);
    let right = rect.right_center() - vec2(10.0, 0.0);
    painter.text(
        right,
        Align2::RIGHT_CENTER,
        count,
        FontId::proportional(COUNT_SIZE),
        color,
    );
    response.clicked()
}

impl NotepadTool {
    pub(in crate::tools::notepad::ui) fn show_notes_panel(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        ui.scope_builder(UiBuilder::new().max_rect(area).id_salt("notes"), |ui| {
            self.searches.everywhere.show(ui, texts);
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                self.show_trash_button(ui, texts, actions);
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ScrollArea::vertical()
                        .id_salt("notes_list")
                        .auto_shrink(false)
                        .min_scrolled_height(0.0)
                        .show(ui, |ui| {
                            // La séparation à tirer est entre la liste et la page.
                            let page = area.right() + splitter::HANDLE;
                            self.show_rows_of_notes(ui, page, texts, actions);
                        });
                });
            });
        });
    }

    /// RG-576 : la note affichée et la page se touchent. À appeler une fois la page dessinée.
    pub(in crate::tools::notepad::ui) fn join_shown_note(&mut self, ui: &Ui, page: f32) {
        if let Some(place) = self.panel.shown_place.take() {
            let [min, max] = [
                pos2(page - 1.0, place.top() + 1.0),
                pos2(page + 1.5, place.bottom() - 1.0),
            ];
            let fill = ui.visuals().window_fill;
            ui.painter()
                .rect_filled(Rect::from_min_max(min, max), 0.0, fill);
        }
    }

    fn show_rows_of_notes(
        &mut self,
        ui: &mut Ui,
        page: f32,
        texts: &Texts,
        actions: &mut Vec<Action>,
    ) {
        let Some(list) = &self.list else { return };
        ui.spacing_mut().item_spacing.y = ROW_GAP;
        let now = Local::now().timestamp();
        let mut changes_in = None;
        let notes: Vec<_> = list.iter().map(|entry| (entry.id, &*entry.name)).collect();
        let found = self.searches.everywhere.filter(&notes);
        let is_empty = found.is_empty() && !notes.is_empty();
        let is_searching = !self.searches.everywhere.text.is_empty();
        // Les résultats d'une recherche gardent leur ordre : d'abord par nom, puis par contenu.
        let found_in = |group| -> Vec<(NoteId, Match)> {
            if is_searching {
                let is_in = |id| group == Group::All || list.has_tab(id);
                found.iter().copied().filter(|each| is_in(each.0)).collect()
            } else {
                let ids = list.ids(group).into_iter();
                ids.map(|id| (id, Match::Name)).collect()
            }
        };
        let mut rows = Vec::new();
        for group in Group::BOTH {
            let notes = found_in(group);
            rows.push(Row::Title(group, notes.len()));
            if is_searching || !self.panel.is_folded[group as usize] {
                rows.extend(
                    notes
                        .into_iter()
                        .map(|(id, matched)| Row::Note(group, id, matched)),
                );
            }
        }
        // RG-578 : le milieu de chaque note, à la verticale, pour en tirer une.
        let mut middles = [Vec::new(), Vec::new()];
        let mut dragged = None;
        for row in rows {
            let (group, id, matched) = match row {
                Row::Title(group, count) => {
                    let name = match group {
                        Group::Open => &texts.open_notes,
                        Group::All => &texts.all_notes,
                    };
                    let is_folded = &mut self.panel.is_folded[group as usize];
                    if show_group(ui, name, count, *is_folded) {
                        *is_folded = !*is_folded;
                        self.is_index_touched = true;
                    }
                    continue;
                }
                Row::Note(group, id, matched) => (group, id, matched),
            };
            let Some(entry) = list.get(id) else { continue };
            let middles = &mut middles[group as usize];
            let top = ui.cursor().top();
            // Une note ouverte est dans les deux groupes : son nom ne se change que là où on l'a demandé.
            if let Some(renaming) = &mut self.panel.renaming
                && renaming.is_at(id, group)
            {
                renaming.show(ui, texts, f32::INFINITY, note_row::PADDING, actions);
                middles.push(f32::midpoint(top, ui.cursor().top()));
                continue;
            }
            let details = if let Match::Content(count) = matched {
                texts.results(count, count >= MOST)
            } else if entry.is_readable {
                let is_recent = now - entry.modified < RECENT;
                let at = if is_recent { now } else { entry.modified };
                let change = if is_recent {
                    u64::try_from(RECENT - (now - entry.modified)).ok()
                } else {
                    GapTexts::age_changes_in(at, now)
                };
                changes_in = changes_in.into_iter().chain(change).min();
                let age = texts.age_and_size(texts.modified_at(at, now), entry.file_bytes);
                let age = texts.protected_note(entry.protection, age);
                match &entry.outside {
                    Some(_) => texts.outside_file(&age),
                    None => age,
                }
            } else {
                texts.unreadable.clone()
            };
            let is_current = !self.panel.is_trash_shown && list.shown() == Some(id);
            let is_pinned = list.is_pinned(id);
            let row = NoteRow {
                id: Id::unique(("note", group, id)),
                name: &entry.name,
                details: &details,
                is_current,
                is_pinned,
                // RG-522
                icon: locked_note::icon(entry.protection, self.is_locked(id)),
                is_open: group == Group::Open,
                close: texts.close_tab(&entry.name),
                page,
            };
            let shown = row.show(ui);
            middles.push(f32::midpoint(top, ui.cursor().top()));
            if is_current && group == Group::Open {
                self.panel.shown_place = Some(shown.place).filter(|place| place.height() > 2.0);
            }
            if shown.is_closed {
                actions.push(Action::Notes(NoteAction::CloseTab(id)));
                continue;
            }
            let mut response = shown.row;
            // Pas pendant une recherche : les rangs seraient ceux des seuls résultats.
            if response.dragged()
                && !is_searching
                && let Some(pointer) = response.interact_pointer_pos()
            {
                let from = middles.len() - 1;
                dragged = Some(Dragged {
                    group,
                    id,
                    from,
                    pointer,
                });
            }
            if let Some(file) = &entry.outside {
                response = response.on_hover_text(&file.path);
            }
            // RG-169, RG-352 : le premier clic a déjà ouvert la note.
            if response.double_clicked() && entry.can_be_renamed() {
                let action = NoteAction::StartRenaming(id, group);
                actions.push(Action::Notes(action));
            } else if response.clicked() && matched != Match::Name {
                actions.push(Action::Notes(NoteAction::ShowFound(id)));
            } else if response.clicked() && !is_current {
                actions.push(Action::Notes(NoteAction::Show(id)));
            }
            let menu = NoteMenu {
                texts,
                entry,
                is_pinned,
                has_folder: self.files.is_some(),
                is_locked: self.is_locked(id),
                has_pin: self.encryption.has_pin,
            };
            menu.show(&response, group, actions);
        }
        if let Some(dragged) = dragged {
            let middles = &middles[dragged.group as usize];
            dragged.follow(ui, list, middles, actions);
        }
        if self.searches.everywhere.is_waiting() {
            ui.weak(&texts.searching);
        } else if is_empty {
            ui.weak(&texts.nothing_found);
        }
        // RG-350 : l'âge affiché reste juste, même sans rien toucher.
        if let Some(seconds) = changes_in {
            ui.ctx().request_repaint_after(Duration::from_secs(seconds));
        }
    }

    /// RG-418 : sans dossier modifiable, il n'y a pas de corbeille.
    fn show_trash_button(&self, ui: &mut Ui, texts: &Texts, actions: &mut Vec<Action>) {
        let text = format!("{} {}", color_icons::TRASH, texts.trash);
        let button = Button::selectable(self.panel.is_trash_shown, text).frame_when_inactive(true);
        let size = [ui.available_width(), LEAST_BUTTON.y];
        let is_enabled = self.files.is_some();
        // Centré sur toute la largeur de la liste (RG-580).
        let add = |ui: &mut Ui| ui.add_sized(size, button);
        let response = ui.add_enabled_ui(is_enabled, add).inner;
        let is_shown = self.panel.is_trash_shown;
        response
            .widget_info(|| WidgetInfo::selected(Role::Button, is_enabled, is_shown, &texts.trash));
        if response.clicked() {
            let action = if is_shown {
                NoteAction::HideTrash
            } else {
                NoteAction::ShowTrash
            };
            actions.push(Action::Notes(action));
        }
    }
}
