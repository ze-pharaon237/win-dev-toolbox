//! Comment Windows vérifiera mon identité avant d'ouvrir cette note (F-100, RG-758).

use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver},
    },
    thread,
};

use eframe::egui::{Context, Ui};

use super::identity_check::AfterCheck;
use crate::{
    system::windows_identity::{Method, Obstacle},
    tools::notepad::{
        NotepadTool,
        domain::notes::{note_index::NoteId, protection::Protection},
        texts::Texts,
    },
    ui::components::{buttons::radio_button, dialogs::dialog},
};

const GAP: f32 = 8.0;
/// Le titre tient sur une ligne, dans les deux langues.
const WIDTH: f32 = 520.0;

pub struct MethodChoice {
    id: NoteId,
    /// Dans l'ordre de `Method::ALL`. Rien tant que Windows n'a pas répondu.
    pub(in crate::tools::notepad) obstacles: Option<[Option<Obstacle>; 2]>,
    answer: Receiver<[Option<Obstacle>; 2]>,
    chosen: Option<Method>,
}

impl MethodChoice {
    fn follow(&mut self) {
        if let Ok(obstacles) = self.answer.try_recv() {
            self.obstacles = Some(obstacles);
            let mut all = Method::ALL.into_iter().zip(obstacles);
            let first = all.find(|(_, obstacle)| obstacle.is_none());
            self.chosen = first.map(|(method, _)| method);
        }
    }

    fn show(&mut self, ui: &mut Ui, texts: &Texts) {
        ui.add_space(GAP);
        ui.label(&texts.method_question);
        for (index, method) in Method::ALL.into_iter().enumerate() {
            ui.add_space(GAP);
            let obstacle = self.obstacles.map(|obstacles| obstacles[index]);
            ui.add_enabled_ui(obstacle == Some(None), |ui| {
                let (is_chosen, name) = (self.chosen == Some(method), texts.method_name(method));
                if radio_button::show(ui, is_chosen, name).clicked() {
                    self.chosen = Some(method);
                }
            });
            let detail = match (obstacle.flatten(), method) {
                (Some(obstacle), _) => texts.obstacle(obstacle),
                (None, Method::Password) => &texts.password_help,
                (None, Method::Hello) => continue,
            };
            radio_button::show_detail(ui, detail);
        }
    }
}

impl NotepadTool {
    pub(in crate::tools::notepad) fn choose_method(&mut self, ctx: &Context, id: NoteId) {
        let find_obstacle = Arc::clone(&self.encryption.find_obstacle);
        let (sender, answer) = mpsc::channel();
        let ctx = ctx.clone();
        // Windows peut mettre un moment à répondre.
        thread::spawn(move || {
            let _ = sender.send(Method::ALL.map(|method| find_obstacle(method)));
            ctx.request_repaint();
        });
        self.encryption.method_choice = Some(MethodChoice {
            id,
            obstacles: None,
            answer,
            chosen: None,
        });
    }

    pub(in crate::tools::notepad) fn show_method_choice(&mut self, ui: &Ui, texts: &Texts) {
        let Some(mut choice) = self.encryption.method_choice.take() else {
            return;
        };
        let list = self.list.as_ref();
        if list.is_none_or(|list| list.get(choice.id).is_none()) {
            return;
        }
        choice.follow();
        let refusal = choice.chosen.is_none().then_some(&*texts.method_question);
        // « Annuler » est le choix par défaut, à droite.
        let buttons = [
            (false, &*texts.common().cancel, None),
            (true, &*texts.encrypt, refusal),
        ];
        let title = &texts.encrypt_with_windows_title;
        let answer = dialog::show_choices(ui.ctx(), title, WIDTH, buttons, false, |ui| {
            choice.show(ui, texts);
        });
        match (answer, choice.chosen) {
            (None, _) => self.encryption.method_choice = Some(choice),
            (Some(true), Some(method)) => {
                let then = AfterCheck::Protect(Protection::with(method));
                self.with_identity(ui.ctx(), choice.id, then, texts);
            }
            _ => self.focus_note(),
        }
    }
}
