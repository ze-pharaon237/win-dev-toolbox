//! La liste des pages : leur ordre, leurs noms et leurs épingles (RG-116, RG-117, RG-163). C'est aussi
//! l'index du disque (RG-141). Sans egui (RG-19).

use serde::{Deserialize, Serialize};

use super::page::{Page, Summary};

#[cfg(test)]
#[path = "page_list_test.rs"]
mod page_list_test;

/// Le numéro d'une page, et de son fichier.
pub type PageId = u32;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: PageId,
    pub name: String,
    pub is_pinned: bool,
    /// Vrai si le fichier est dans `session/`. C'est sa place sur le disque qui le dit, pas l'index.
    #[serde(skip)]
    pub is_kept: bool,
    pub summary: Summary,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PageList {
    entries: Vec<Entry>,
    /// RG-122 : la page affichée.
    pub current: PageId,
    /// Le plus grand numéro déjà donné : un numéro ne sert qu'une fois.
    last_id: PageId,
    /// RG-134 : faux tant que l'outil est ouvert. Encore faux à l'ouverture suivante, l'appli ne
    /// s'est pas fermée normalement.
    pub is_closed: bool,
}

impl PageList {
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &Entry> {
        self.entries.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, id: PageId) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    pub fn get_mut(&mut self, id: PageId) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|entry| entry.id == id)
    }

    pub fn ids(&self) -> Vec<PageId> {
        self.entries.iter().map(|entry| entry.id).collect()
    }

    /// RG-116 : le numéro du prochain « Token N ». `number` lit celui d'un nom, s'il en a un.
    pub fn next_number(&self, number: impl Fn(&str) -> Option<u32>) -> u32 {
        let numbers = self.entries.iter().filter_map(|entry| number(&entry.name));
        numbers.max().unwrap_or(0).saturating_add(1)
    }

    /// Ajoute une page, sous `after` ou à la fin. Rend son numéro.
    pub fn add(&mut self, page: &Page, after: Option<PageId>) -> PageId {
        self.last_id += 1;
        self.insert(self.last_id, page, false, after);
        self.last_id
    }

    /// Ajoute une page trouvée sur le disque.
    pub fn insert(&mut self, id: PageId, page: &Page, is_kept: bool, after: Option<PageId>) {
        self.last_id = self.last_id.max(id);
        let place = after
            .and_then(|after| self.entries.iter().position(|entry| entry.id == after))
            .map_or(self.entries.len(), |place| place + 1);
        self.entries.insert(
            place,
            Entry {
                id,
                name: page.name.clone(),
                is_pinned: page.is_pinned,
                is_kept,
                summary: page.summary.clone(),
            },
        );
        self.group_pins();
    }

    /// RG-163 : les pages épinglées en haut. Le tri ne change pas l'ordre à l'intérieur d'un groupe.
    pub fn group_pins(&mut self) {
        self.entries.sort_by_key(|entry| !entry.is_pinned);
    }

    /// RG-163 : dernière du groupe des épinglées, ou première sous ce groupe.
    pub fn set_pinned(&mut self, id: PageId, is_pinned: bool) {
        let Some(place) = self.entries.iter().position(|entry| entry.id == id) else {
            return;
        };
        let mut entry = self.entries.remove(place);
        entry.is_pinned = is_pinned;
        let pins = self.entries.iter().filter(|entry| entry.is_pinned).count();
        self.entries.insert(pins, entry);
    }

    /// Si c'est la page affichée, sa voisine la remplace.
    pub fn remove(&mut self, id: PageId) {
        let Some(place) = self.entries.iter().position(|entry| entry.id == id) else {
            return;
        };
        self.entries.remove(place);
        if self.current == id {
            let next = self.entries.get(place).or(self.entries.last());
            self.current = next.map_or(0, |entry| entry.id);
        }
    }

    pub fn retain(&mut self, keeps: impl Fn(&Entry) -> bool) {
        let gone = self.iter().filter(|entry| !keeps(entry));
        for id in gone.map(|entry| entry.id).collect::<Vec<_>>() {
            self.remove(id);
        }
    }

    /// Un numéro déjà pris par un fichier du disque ne sera pas donné à une autre page.
    pub fn reserve(&mut self, id: PageId) {
        self.last_id = self.last_id.max(id);
    }

    /// Après une lecture du disque : la page affichée existe toujours.
    pub fn check_current(&mut self) {
        if self.get(self.current).is_none() {
            self.current = self.entries.first().map_or(0, |entry| entry.id);
        }
    }
}
