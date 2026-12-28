//! Attrape ce qu'un champ secret copie, avant qu'egui ne le donne au presse-papiers ordinaire
//! (RG-198). Le bouton, `Ctrl` + `C`, « Couper » et le menu passent tous par là.

use eframe::egui::{OutputCommand, Ui};

/// Affiche `show`, et rend à part le texte qu'il vient de copier.
pub fn catch<R>(ui: &mut Ui, show: impl FnOnce(&mut Ui) -> R) -> (R, Option<String>) {
    let before = ui.output(|output| output.commands.len());
    let result = show(ui);
    let mut copied = None;
    ui.output_mut(|output| {
        let start = before.min(output.commands.len());
        for command in output.commands.split_off(start) {
            match command {
                OutputCommand::CopyText(text) => copied = Some(text),
                other => output.commands.push(other),
            }
        }
    });
    (result, copied)
}
