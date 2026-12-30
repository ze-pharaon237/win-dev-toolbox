//! Dans une liste déroulante ouverte, une lettre mène au choix qui commence par elle (RG-449).

use eframe::egui::{Event, Key, Response, Ui};

#[cfg(test)]
#[path = "first_letter_test.rs"]
mod first_letter_test;

/// Le choix suivant dont le nom commence par `key`, après `current`, puis en repartant du début.
pub fn next<'a>(
    names: impl Iterator<Item = &'a str>,
    current: Option<usize>,
    key: Key,
) -> Option<usize> {
    // Le nom d'une touche qui écrit une lettre ou un chiffre est ce seul caractère.
    let mut typed = key.name().chars();
    let (Some(letter), None) = (typed.next(), typed.next()) else {
        return None;
    };
    let starts = |name: &str| name.starts_with([letter, letter.to_ascii_lowercase()]);
    let found: Vec<usize> = names
        .enumerate()
        .filter_map(|(at, name)| starts(name).then_some(at))
        .collect();
    let after = found.iter().find(|at| Some(**at) > current);
    after.or(found.first()).copied()
}

/// Pour une liste d'egui : la lettre tapée y déplace le clavier, puis `Entrée` choisit.
pub fn follow(ui: &Ui, choices: &[(Response, &str)]) {
    let key = ui.input(|input| {
        input.events.iter().find_map(|event| match event {
            Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } if !modifiers.command && !modifiers.alt => Some(*key),
            _ => None,
        })
    });
    let current = choices.iter().position(|(choice, _)| choice.has_focus());
    let names = choices.iter().map(|(_, name)| *name);
    if let Some(at) = key.and_then(|key| next(names, current, key)) {
        choices[at].0.request_focus();
        choices[at].0.scroll_to_me(None);
    }
}
