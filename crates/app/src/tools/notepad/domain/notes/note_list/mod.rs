//! La liste des notes, leurs onglets et leurs épingles (F-70, RG-350 à RG-352, RG-415, RG-419).
//! Sans egui (RG-19).

use std::cmp::Reverse;

use chrono::NaiveDate;

use super::{
    note_index::{Index, NoteId, Position, Tab},
    outside_file::{FileFormat, OutsideFile},
    protection::Protection,
    trash::RemovedNote,
};

#[cfg(test)]
#[path = "note_list_test.rs"]
mod note_list_test;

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
    pin: Option<usize>,
    tab: Option<(usize, Tab)>,
}

#[derive(Debug, Default)]
pub struct NoteList {
    /// Dans l'ordre du panneau.
    entries: Vec<Entry>,
    pins: Vec<NoteId>,
    tabs: Vec<Tab>,
    shown: Option<NoteId>,
    /// La dernière supprimée en premier (RG-414).
    trash: Vec<RemovedNote>,
    /// Le plus grand numéro déjà donné : un numéro ne sert qu'une fois.
    last_id: NoteId,
}

impl NoteList {
    /// Ce que le disque contient. L'index peut citer des notes qui n'existent plus.
    pub fn new(entries: Vec<Entry>, mut trash: Vec<RemovedNote>, index: &Index) -> Self {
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
        let shown = index
            .shown
            .filter(|id| tabs.iter().any(|tab| tab.id == *id))
            .or_else(|| tabs.first().map(|tab| tab.id));
        trash.sort_by_key(|removed| Reverse((removed.removed_on, removed.entry.id)));
        let ids = entries.iter().chain(trash.iter().map(|each| &each.entry));
        let last_id = ids.map(|entry| entry.id).max().unwrap_or(0);
        let mut list = Self {
            entries,
            pins,
            tabs,
            shown,
            trash,
            last_id,
        };
        list.sort();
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

    /// RG-350, RG-415 : les épinglées, puis les autres, la plus récente en premier.
    fn sort(&mut self) {
        let pins = &self.pins;
        self.entries.sort_by_key(|entry| {
            let pin = pins.iter().position(|id| *id == entry.id);
            let age = Reverse((entry.modified, entry.id));
            (pin.unwrap_or(usize::MAX), pin.is_none().then_some(age))
        });
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = &Entry> {
        self.entries.iter()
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

    pub fn add(&mut self, entry: Entry) {
        self.entries.push(entry);
        self.sort();
    }

    /// Son fichier vient d'être écrit.
    pub fn saved(&mut self, id: NoteId, modified: i64) {
        if let Some(entry) = self.get_mut(id) {
            entry.modified = modified;
            entry.has_file = true;
        }
        self.sort();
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

    /// RG-415 : la dernière du groupe.
    pub fn set_pinned(&mut self, id: NoteId, is_pinned: bool) {
        self.pins.retain(|pin| *pin != id);
        if is_pinned {
            self.pins.push(id);
        }
        self.sort();
    }

    // --- Onglets ---

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn shown(&self) -> Option<NoteId> {
        self.shown
    }

    pub fn has_tab(&self, id: NoteId) -> bool {
        self.tabs.iter().any(|tab| tab.id == id)
    }

    /// RG-351, RG-419 : à la fin, si elle n'en a pas déjà un.
    pub fn show(&mut self, id: NoteId) {
        if !self.has_tab(id) {
            self.tabs.push(Tab {
                id,
                position: Position::default(),
            });
        }
        self.shown = Some(id);
    }

    /// RG-419 : si elle était affichée, son voisin la remplace.
    pub fn close_tab(&mut self, id: NoteId) {
        let Some(place) = self.tabs.iter().position(|tab| tab.id == id) else {
            return;
        };
        self.tabs.remove(place);
        if self.shown == Some(id) {
            let next = self.tabs.get(place).or(self.tabs.last());
            self.shown = next.map(|tab| tab.id);
        }
    }

    /// Glisse un onglet jusqu'au rang `to`.
    pub fn move_tab(&mut self, id: NoteId, to: usize) {
        if let Some(from) = self.tabs.iter().position(|tab| tab.id == id) {
            let tab = self.tabs.remove(from);
            self.tabs.insert(to.min(self.tabs.len()), tab);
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
            was_shown: self.shown == Some(id),
            pin: self.pins.iter().position(|pin| *pin == id),
            tab: tab.map(|place| (place, self.tabs[place])),
        };
        self.pins.retain(|pin| *pin != id);
        self.close_tab(id);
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
        self.entries.push(taken.entry);
        if let Some(place) = taken.pin {
            self.pins.insert(place.min(self.pins.len()), id);
        }
        if let Some((place, tab)) = taken.tab {
            self.tabs.insert(place.min(self.tabs.len()), tab);
        }
        self.sort();
    }

    /// RG-414 : sans onglet ni épingle.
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
