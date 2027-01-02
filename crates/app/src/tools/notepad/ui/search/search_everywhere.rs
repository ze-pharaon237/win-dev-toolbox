//! « Rechercher partout », dans le panneau : par nom, puis par contenu (F-73, RG-360, RG-365, RG-427).

use std::{collections::BTreeMap, sync::Arc};

use eframe::egui::{Context, Key, Modifiers, TextEdit, Ui, WidgetInfo, accesskit::Role};

use super::search_bar::NoteSearch;
use crate::ui::components::{card, line_field};
use crate::{
    core::worker::{Cancel, Cancelled, Outcome, Worker},
    tools::notepad::{
        NotepadTool,
        domain::{
            notes::{
                note_files::{Access, NoteFiles},
                note_index::NoteId,
            },
            search::{self, Found, Query},
            text::note_text::Lines,
        },
        texts::Texts,
    },
};

/// Ce que le thread doit chercher.
pub struct EverywhereSearch {
    query: Query,
    /// Le texte de celles qui sont en mémoire. Les autres sont lues sur le disque.
    notes: Vec<(NoteId, Option<Lines>)>,
    files: Option<NoteFiles>,
}

impl EverywhereSearch {
    /// Le nombre de résultats de chaque note qui en a.
    pub fn run(self, cancel: &Cancel) -> Result<BTreeMap<NoteId, usize>, Cancelled> {
        let mut found = BTreeMap::new();
        for (id, lines) in self.notes {
            cancel.check()?;
            let lines = lines.or_else(|| {
                // RG-417, RG-530 : une note illisible ou verrouillée est ignorée.
                let note = self.files.as_ref()?.read_copy(id, Access::Usual).ok()?;
                // RG-469 : ce que je verrai en l'ouvrant.
                Some(note.source.map_or(note.lines, |source| source.lines))
            });
            let count = match lines {
                Some(lines) => search::find(&lines, &self.query, cancel)?.len(),
                None => 0,
            };
            if count > 0 {
                found.insert(id, count);
            }
        }
        Ok(found)
    }
}

/// Le champ du panneau, et ce qui a été trouvé.
#[derive(Default)]
pub struct Everywhere {
    pub text: String,
    asked: String,
    /// Vide pendant la recherche.
    pub found: Option<BTreeMap<NoteId, usize>>,
}

/// Pourquoi une note est dans la liste.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Match {
    /// Rien n'est cherché, ou son nom correspond.
    Name,
    /// Le nombre de résultats dans son texte.
    Content(usize),
}

impl Everywhere {
    pub fn show(&mut self, ui: &mut Ui, texts: &Texts) {
        let id = ui.make_persistent_id("search_everywhere");
        let field = TextEdit::singleline(&mut self.text)
            .id(id)
            .hint_text(&texts.search_everywhere)
            .desired_width(f32::INFINITY);
        let response = ui.scope(|ui| {
            card::use_page_fields(ui);
            line_field::add(ui, field)
        });
        let response = response.inner;
        // `Échap` a déjà retiré le clavier au champ. Ici, elle le vide, et rien d'autre ne la reçoit.
        if response.lost_focus()
            && !self.text.is_empty()
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
        {
            self.text.clear();
            response.request_focus();
        }
        let name = &texts.search_everywhere;
        response.widget_info(|| WidgetInfo::labeled(Role::SearchInput, true, name));
    }

    /// Les notes à montrer, dans l'ordre : d'abord par nom, puis par contenu.
    pub fn filter(&self, notes: &[(NoteId, &str)]) -> Vec<(NoteId, Match)> {
        let Some(query) = Query::new(&self.text) else {
            return notes.iter().map(|(id, _)| (*id, Match::Name)).collect();
        };
        let (by_name, others): (Vec<_>, Vec<_>) =
            notes.iter().partition(|(_, name)| query.is_in(name));
        let by_name = by_name.into_iter().map(|(id, _)| (id, Match::Name));
        let by_content = others.into_iter().filter_map(|(id, _)| {
            let count = self.found.as_ref()?.get(&id)?;
            Some((id, Match::Content(*count)))
        });
        by_name.chain(by_content).collect()
    }

    /// RG-530 : une note vient d'être verrouillée ou déverrouillée.
    pub fn search_again(&mut self) {
        self.asked.clear();
    }

    pub fn is_waiting(&self) -> bool {
        self.found.is_none() && Query::new(&self.text).is_some()
    }
}

/// Les deux recherches : dans la note, et partout.
pub struct Searches {
    /// RG-360 : chercher ne retarde ni la lecture ni l'enregistrement.
    pub in_note: Worker<NoteSearch, (NoteId, Vec<Found>)>,
    pub in_all: Worker<EverywhereSearch, BTreeMap<NoteId, usize>>,
    pub everywhere: Everywhere,
    /// RG-427 : ce qu'il faut chercher dans cette note, dès qu'elle sera affichée.
    pub wanted: Option<(NoteId, String)>,
}

impl Searches {
    /// `pause` : appelée avant chaque recherche.
    pub fn new(pause: &Arc<dyn Fn() + Send + Sync>) -> Self {
        let (note_pause, everywhere_pause) = (Arc::clone(pause), Arc::clone(pause));
        Self {
            in_note: Worker::new(move |wanted: NoteSearch, cancel: &_| {
                note_pause();
                let found = search::find(&wanted.lines, &wanted.query, cancel)?;
                Ok((wanted.id, found))
            }),
            in_all: Worker::new(move |wanted: EverywhereSearch, cancel: &_| {
                everywhere_pause();
                wanted.run(cancel)
            }),
            everywhere: Everywhere::default(),
            wanted: None,
        }
    }
}

impl NotepadTool {
    pub(in crate::tools::notepad) fn follow_everywhere(&mut self, ctx: &Context) {
        if let Some((outcome, _)) = self.searches.in_all.poll() {
            self.searches.everywhere.found = Some(match outcome {
                Outcome::Done(found) => found,
                Outcome::Crashed => BTreeMap::new(),
            });
        }
        if self.searches.everywhere.text == self.searches.everywhere.asked {
            return;
        }
        self.searches
            .everywhere
            .asked
            .clone_from(&self.searches.everywhere.text);
        self.searches.everywhere.found = None;
        let (Some(query), Some(list)) = (Query::new(&self.searches.everywhere.text), &self.list)
        else {
            return self.searches.in_all.cancel();
        };
        let notes = list.iter().map(|entry| {
            // RG-530 : verrouillée, son texte peut être encore en mémoire, le temps d'être enregistré.
            let is_shown = !self.is_locked(entry.id);
            let note = self.loaded().find(|note| is_shown && note.id == entry.id);
            let lines = note.map(|note| note.shown_editing().text().lines().clone());
            (entry.id, lines)
        });
        let search = EverywhereSearch {
            query,
            notes: notes.collect(),
            files: self.files.clone(),
        };
        let ctx = ctx.clone();
        self.searches
            .in_all
            .submit(search, move || ctx.request_repaint());
    }
}
