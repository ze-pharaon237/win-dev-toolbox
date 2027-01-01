//! La liste des notes, celles qui sont ouvertes et leurs épingles (F-70, RG-351, RG-352, RG-415, RG-419,
//! RG-574, RG-578, RG-579). Le code appelle « onglet » (`Tab`) une note ouverte, comme l'index.
//! Sans egui (RG-19).

use std::{cmp::Reverse, collections::HashMap};

use chrono::NaiveDate;

use super::{
    note_files::FileState,
    note_index::{Index, NoteId, Position, Tab},
    outside_file::{FileFormat, OutsideFile},
    protection::Protection,
    trash::RemovedNote,
};

#[cfg(test)]
#[path = "note_list_test.rs"]
mod note_list_test;

/// RG-574 : les deux groupes de la liste. Une note ouverte est dans les deux.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Open,
    All,
}

impl Group {
    pub const BOTH: [Self; 2] = [Self::Open, Self::All];
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub id: NoteId,
    pub name: String,
    /// En secondes depuis 1970.
    pub modified: i64,
    /// Faux tant que rien n'a été écrit sur le disque.
    pub has_file: bool,
    /// RG-417
    pub is_readable: bool,
    /// RG-445 : un fichier modifié sur place, hors du dossier de l'appli.
    pub outside: Option<OutsideFile>,
    /// RG-458 : une copie de secours l'attend sur le disque.
    pub has_backup: bool,
    /// RG-460 : sa taille quand elle n'est pas en mémoire, en octets.
    pub bytes: usize,
    /// RG-577 : la taille de son fichier, en octets. Rien tant qu'il n'existe pas.
    pub file_bytes: Option<usize>,
    /// RG-522
    pub protection: Protection,
}

impl Entry {
    /// RG-417, RG-447
    pub fn can_be_renamed(&self) -> bool {
        self.is_readable && self.outside.is_none()
    }
}

/// Une note qui vient d'être supprimée, et de quoi la remettre à sa place (RG-361).
#[derive(Clone, Debug)]
pub struct Taken {
    pub entry: Entry,
    pub was_shown: bool,
    /// Ses rangs dans `NoteList`.
    place: usize,
    pin: Option<usize>,
    tab: Option<(usize, Tab)>,
    open_pin: Option<usize>,
}

#[derive(Debug, Default)]
pub struct NoteList {
    /// L'ordre de « Toutes », sans tenir compte des épingles : une épinglée y garde sa place, et la
    /// retrouve sans son épingle (RG-578). L'ordre de l'écran est donné par `ids`.
    entries: Vec<Entry>,
    /// Les épinglées, dans l'ordre où « Toutes » les montre.
    pins: Vec<NoteId>,
    /// Comme `entries`, pour « Ouvertes ».
    tabs: Vec<Tab>,
    /// Comme `pins`, pour « Ouvertes ».
    open_pins: Vec<NoteId>,
    shown: Option<NoteId>,
    /// La dernière supprimée en premier (RG-414).
    trash: Vec<RemovedNote>,
    /// Le plus grand numéro déjà donné : un numéro ne sert qu'une fois.
    last_id: NoteId,
}

impl NoteList {
    /// Ce que le disque contient. L'index peut citer des notes qui n'existent plus.
    pub fn new(mut entries: Vec<Entry>, mut trash: Vec<RemovedNote>, index: &Index) -> Self {
        let exists = |id: NoteId| entries.iter().any(|entry| entry.id == id);
        let mut tabs = index.tabs.clone();
        tabs.retain(|tab| exists(tab.id));
        // RG-458 : après une coupure, une note non enregistrée retrouve toujours son onglet.
        for entry in entries.iter().filter(|entry| entry.has_backup) {
            if !tabs.iter().any(|tab| tab.id == entry.id) {
                tabs.push(Tab {
                    id: entry.id,
                    position: Position::default(),
                });
            }
        }
        let mut pins = index.pins.clone();
        pins.retain(|id| exists(*id));
        // RG-578 : l'ordre retenu. Une note qu'il ne cite pas passe devant, la plus récente en premier :
        // c'est aussi ce qui range les notes d'une version précédente, qui n'avait pas d'ordre.
        let ranks: HashMap<NoteId, usize> = index.order.iter().copied().zip(0..).collect();
        entries.sort_by_key(|entry| {
            let rank = ranks.get(&entry.id).copied();
            (rank, Reverse((entry.modified, entry.id)))
        });
        // RG-578 : l'ordre d'« Ouvertes » n'est pas retenu. Au départ, c'est celui de « Toutes ».
        tabs.sort_by_key(|tab| entries.iter().position(|entry| entry.id == tab.id));
        trash.sort_by_key(|removed| Reverse((removed.removed_on, removed.entry.id)));
        let ids = entries.iter().chain(trash.iter().map(|each| &each.entry));
        let last_id = ids.map(|entry| entry.id).max().unwrap_or(0);
        let is_open = |id: &NoteId| tabs.iter().any(|tab| tab.id == *id);
        let open_pins = pins.iter().copied().filter(is_open).collect();
        let mut list = Self {
            entries,
            pins,
            tabs,
            open_pins,
            shown: None,
            trash,
            last_id,
        };
        let first = list.ids(Group::Open).first().copied();
        list.shown = index.shown.filter(|id| list.has_tab(*id)).or(first);
        list
    }

    /// Ce qui sera retrouvé à l'ouverture suivante. RG-354 : pas une note sans fichier ni copie de secours.
    pub fn index(&self) -> Index {
        let has_file = |id: NoteId| {
            let entry = self.get(id);
            entry.is_some_and(|entry| entry.has_file || entry.has_backup)
        };
        Index {
            shown: self.shown.filter(|id| has_file(*id)),
            tabs: self
                .tabs
                .iter()
                .copied()
                .filter(|tab| has_file(tab.id))
                .collect(),
            pins: self
                .pins
                .iter()
                .copied()
                .filter(|id| has_file(*id))
                .collect(),
            order: self
                .entries
                .iter()
                .map(|entry| entry.id)
                .filter(|id| has_file(*id))
                .collect(),
            removed: self
                .trash
                .iter()
                .map(|removed| (removed.entry.id, removed.removed_on))
                .collect(),
            outside: self
                .entries
                .iter()
                .filter_map(|entry| Some((entry.id, entry.outside.as_ref()?.path.clone())))
                .collect(),
            ..Index::default()
        }
    }

    // --- Les deux groupes (RG-574, RG-578) ---

    /// Dans l'ordre de l'écran : les épinglées en haut (RG-415), puis les autres.
    pub fn ids(&self, group: Group) -> Vec<NoteId> {
        let (pins, all): (_, Vec<_>) = match group {
            Group::Open => (
                &self.open_pins,
                self.tabs.iter().map(|tab| tab.id).collect(),
            ),
            Group::All => (
                &self.pins,
                self.entries.iter().map(|entry| entry.id).collect(),
            ),
        };
        let others = all.into_iter().filter(|id| !self.is_pinned(*id));
        pins.iter().copied().chain(others).collect()
    }

    /// Le rang le plus proche de `to` où cette note peut aller : les épinglées restent en haut.
    pub fn allowed_rank(&self, group: Group, id: NoteId, to: usize) -> usize {
        let ids = self.ids(group);
        let pinned = ids.iter().filter(|id| self.is_pinned(**id)).count();
        if self.is_pinned(id) {
            to.min(pinned.saturating_sub(1))
        } else {
            to.max(pinned).min(ids.len().saturating_sub(1))
        }
    }

    /// Glisse une note jusqu'au rang `to` de ce groupe. L'autre groupe ne change pas.
    pub fn move_to(&mut self, group: Group, id: NoteId, to: usize) {
        let to = self.allowed_rank(group, id, to);
        let mut ids = self.ids(group);
        let Some(from) = ids.iter().position(|each| *each == id) else {
            return;
        };
        ids.remove(from);
        if self.is_pinned(id) {
            let pins = match group {
                Group::Open => &mut self.open_pins,
                Group::All => &mut self.pins,
            };
            pins.retain(|pin| *pin != id);
            pins.insert(to, id);
            return;
        }
        // Juste avant celle qui la suivra à l'écran, ou tout en bas.
        let next = ids.get(to).copied();
        match group {
            Group::Open => move_before(&mut self.tabs, |tab| tab.id, id, next),
            Group::All => move_before(&mut self.entries, |entry| entry.id, id, next),
        }
    }

    /// Dans l'ordre de « Toutes ».
    pub fn iter(&self) -> impl Iterator<Item = &Entry> {
        self.ids(Group::All)
            .into_iter()
            .filter_map(|id| self.get(id))
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, id: NoteId) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    fn get_mut(&mut self, id: NoteId) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|entry| entry.id == id)
    }

    pub fn name(&self, id: NoteId) -> &str {
        self.get(id).map_or("", |entry| &entry.name)
    }

    /// Rien pour une note de l'appli.
    pub fn format(&self, id: NoteId) -> Option<FileFormat> {
        self.get(id)?.outside.as_ref().map(|file| file.format)
    }

    /// RG-443 : ce fichier est déjà dans la liste.
    pub fn outside(&self, file: &OutsideFile) -> Option<NoteId> {
        let mut entries = self.entries.iter();
        let entry = entries.find(|entry| entry.outside.as_ref() == Some(file));
        entry.map(|entry| entry.id)
    }

    // --- Créer, changer ---

    /// Un numéro jamais donné, pour une note ou un fichier.
    pub fn new_id(&mut self) -> NoteId {
        self.last_id += 1;
        self.last_id
    }

    /// RG-352 : le numéro de la prochaine « Note N ». `number` lit celui d'un nom, s'il en a un.
    pub fn next_number(&self, number: impl Fn(&str) -> Option<u32>) -> u32 {
        let numbers = self.entries.iter().filter_map(|entry| number(&entry.name));
        numbers.max().unwrap_or(0).saturating_add(1)
    }

    /// Une note qui n'a pas encore de fichier.
    pub fn create(&mut self, name: String, now: i64) -> NoteId {
        let id = self.new_id();
        self.add(Entry {
            id,
            name,
            modified: now,
            is_readable: true,
            ..Entry::default()
        });
        id
    }

    /// RG-579 : en haut, sous les épinglées.
    pub fn add(&mut self, entry: Entry) {
        self.entries.insert(0, entry);
    }

    /// Son fichier vient d'être écrit.
    pub fn saved(&mut self, id: NoteId, file: FileState) {
        if let Some(entry) = self.get_mut(id) {
            entry.modified = file.modified;
            entry.file_bytes = Some(file.bytes);
            entry.has_file = true;
        }
    }

    /// RG-458
    pub fn set_backup(&mut self, id: NoteId, has_backup: bool) {
        if let Some(entry) = self.get_mut(id) {
            entry.has_backup = has_backup;
        }
    }

    pub fn has_backup(&self, id: NoteId) -> bool {
        self.get(id).is_some_and(|entry| entry.has_backup)
    }

    /// RG-522
    pub fn protection(&self, id: NoteId) -> Protection {
        self.get(id)
            .map_or(Protection::None, |entry| entry.protection)
    }

    pub fn set_protection(&mut self, id: NoteId, protection: Protection) {
        if let Some(entry) = self.get_mut(id) {
            entry.protection = protection;
        }
    }

    /// RG-460 : elle quitte la mémoire.
    pub fn set_bytes(&mut self, id: NoteId, bytes: usize) {
        if let Some(entry) = self.get_mut(id) {
            entry.bytes = bytes;
        }
    }

    /// Le nom tient sur une ligne : c'est aussi une ligne du fichier. Rend l'ancien.
    pub fn rename(&mut self, id: NoteId, name: &str) -> Option<String> {
        let name = name.chars().filter(|letter| !letter.is_control()).collect();
        let entry = self.get_mut(id)?;
        Some(std::mem::replace(&mut entry.name, name))
    }

    /// RG-417
    pub fn unreadable(&mut self, id: NoteId) {
        if let Some(entry) = self.get_mut(id) {
            entry.is_readable = false;
        }
    }

    pub fn is_pinned(&self, id: NoteId) -> bool {
        self.pins.contains(&id)
    }

    /// RG-415 : la dernière des épinglées. Sans son épingle, elle retrouve sa place (RG-578).
    pub fn set_pinned(&mut self, id: NoteId, is_pinned: bool) {
        self.pins.retain(|pin| *pin != id);
        self.open_pins.retain(|pin| *pin != id);
        if is_pinned {
            self.pins.push(id);
            if self.has_tab(id) {
                self.open_pins.push(id);
            }
        }
    }

    // --- Notes ouvertes ---

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn shown(&self) -> Option<NoteId> {
        self.shown
    }

    pub fn has_tab(&self, id: NoteId) -> bool {
        self.tabs.iter().any(|tab| tab.id == id)
    }

    /// RG-579 : en haut sous les épinglées, si elle n'est pas déjà ouverte.
    pub fn show(&mut self, id: NoteId) {
        if !self.has_tab(id) {
            let position = Position::default();
            self.tabs.insert(0, Tab { id, position });
            if self.is_pinned(id) {
                self.open_pins.insert(0, id);
            }
        }
        self.shown = Some(id);
    }

    /// RG-419 : si elle était affichée, son voisin la remplace.
    pub fn close_tab(&mut self, id: NoteId) {
        let mut ids = self.ids(Group::Open);
        let Some(place) = ids.iter().position(|each| *each == id) else {
            return;
        };
        ids.remove(place);
        self.tabs.retain(|tab| tab.id != id);
        self.open_pins.retain(|pin| *pin != id);
        if self.shown == Some(id) {
            self.shown = ids.get(place).or(ids.last()).copied();
        }
    }

    pub fn position(&self, id: NoteId) -> Position {
        let tab = self.tabs.iter().find(|tab| tab.id == id);
        tab.map(|tab| tab.position).unwrap_or_default()
    }

    pub fn set_position(&mut self, id: NoteId, position: Position) {
        if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) {
            tab.position = position;
        }
    }

    // --- Supprimer, restaurer (RG-361, RG-362) ---

    pub fn trash(&self) -> &[RemovedNote] {
        &self.trash
    }

    /// La note quitte la liste, sans passer par la corbeille.
    pub fn take(&mut self, id: NoteId) -> Option<Taken> {
        let place = self.entries.iter().position(|entry| entry.id == id)?;
        let tab = self.tabs.iter().position(|tab| tab.id == id);
        let taken = Taken {
            entry: self.entries.remove(place),
            place,
            was_shown: self.shown == Some(id),
            pin: self.pins.iter().position(|pin| *pin == id),
            tab: tab.map(|place| (place, self.tabs[place])),
            open_pin: self.open_pins.iter().position(|pin| *pin == id),
        };
        self.close_tab(id);
        self.pins.retain(|pin| *pin != id);
        Some(taken)
    }

    pub fn throw_away(&mut self, entry: Entry, today: NaiveDate) {
        self.trash.insert(
            0,
            RemovedNote {
                entry,
                removed_on: today,
            },
        );
    }

    /// « Annuler » : tout revient, à la même place.
    pub fn put_back(&mut self, taken: Taken) {
        let id = taken.entry.id;
        self.trash.retain(|removed| removed.entry.id != id);
        let place = taken.place.min(self.entries.len());
        self.entries.insert(place, taken.entry);
        if let Some(place) = taken.pin {
            self.pins.insert(place.min(self.pins.len()), id);
        }
        if let Some((place, tab)) = taken.tab {
            self.tabs.insert(place.min(self.tabs.len()), tab);
        }
        if let Some(place) = taken.open_pin {
            self.open_pins.insert(place.min(self.open_pins.len()), id);
        }
    }

    /// RG-414 : fermée et sans épingle.
    pub fn restore(&mut self, id: NoteId) {
        if let Some(removed) = self.erase(id) {
            self.add(removed.entry);
        }
    }

    /// Quitte la corbeille pour de bon.
    pub fn erase(&mut self, id: NoteId) -> Option<RemovedNote> {
        let place = self.trash.iter().position(|each| each.entry.id == id)?;
        Some(self.trash.remove(place))
    }
}

/// Déplace l'élément `id` juste avant l'élément `next`, ou tout en bas.
fn move_before<T>(
    items: &mut Vec<T>,
    id_of: impl Fn(&T) -> NoteId,
    id: NoteId,
    next: Option<NoteId>,
) {
    let Some(from) = items.iter().position(|item| id_of(item) == id) else {
        return;
    };
    let item = items.remove(from);
    let to = items.iter().position(|item| Some(id_of(item)) == next);
    items.insert(to.unwrap_or(items.len()), item);
}
