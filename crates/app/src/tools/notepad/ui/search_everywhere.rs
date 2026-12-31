//! « Rechercher partout », dans le panneau : par nom, puis par contenu (F-73, RG-360, RG-365, RG-427).

use std::collections::BTreeMap;

use eframe::egui::{Context, Key, Modifiers, TextEdit, Ui, WidgetInfo, accesskit::Role};

use crate::{
    core::worker::{Cancel, Cancelled, Outcome},
    tools::notepad::{
        NotepadTool,
        domain::{
            note_files::{Access, NoteFiles},
            note_index::NoteId,
            note_text::Lines,
            search::{self, Query},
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
        let response = ui.add(field);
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

impl NotepadTool {
    pub(in crate::tools::notepad) fn follow_everywhere(&mut self, ctx: &Context) {
        if let Some((outcome, _)) = self.everywhere_searcher.poll() {
            self.everywhere.found = Some(match outcome {
                Outcome::Done(found) => found,
                Outcome::Crashed => BTreeMap::new(),
            });
        }
        if self.everywhere.text == self.everywhere.asked {
            return;
        }
        self.everywhere.asked.clone_from(&self.everywhere.text);
        self.everywhere.found = None;
        let (Some(query), Some(list)) = (Query::new(&self.everywhere.text), &self.list) else {
            return self.everywhere_searcher.cancel();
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
        self.everywhere_searcher
            .submit(search, move || ctx.request_repaint());
    }
}
