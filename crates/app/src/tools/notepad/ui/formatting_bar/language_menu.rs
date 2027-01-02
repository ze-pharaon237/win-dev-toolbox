//! Le choix du langage d'un bloc de code (RG-342, RG-425) et de sa tabulation (RG-441) : dans la
//! barre, dans l'en-tête du bloc et dans celui d'un bloc agrandi.

use eframe::egui::{Response, Ui};
use egui_phosphor::regular as icons;

use super::{
    bar_menu::{self, Item},
    formatted,
};
use crate::{
    core::code_colors::CodeLanguage,
    tools::notepad::{
        domain::text::{
            block_height::BlockHeight, code_indent::CodeIndent, line_kind::LineKind,
            note_text::Lines, outline, style::Style,
        },
        texts::Texts,
    },
};

/// `button` ouvre le menu. `is_asked` : son raccourci vient d'être pressé.
pub fn show(
    ui: &Ui,
    button: &Response,
    is_asked: bool,
    texts: &Texts,
    current: Option<CodeLanguage>,
) -> Option<CodeLanguage> {
    let items = CodeLanguage::ALL.map(|language| {
        let is_current = current == Some(language);
        let name = texts.language_name(language);
        let mark = if is_current { icons::CHECK } else { " " };
        Item {
            name,
            text: formatted(ui, &format!("{name}  {mark}"), Style::default()),
            is_current,
        }
    });
    bar_menu::show(ui, button, is_asked, items.into()).map(|chosen| CodeLanguage::ALL[chosen])
}

/// RG-441
pub fn show_indents(
    ui: &Ui,
    button: &Response,
    texts: &Texts,
    current: CodeIndent,
) -> Option<CodeIndent> {
    let items = CodeIndent::ALL.map(|indent| {
        let is_current = current == indent;
        let name = texts.indent_name(indent);
        let mark = if is_current { icons::CHECK } else { " " };
        Item {
            name,
            text: formatted(ui, &format!("{name}  {mark}"), Style::default()),
            is_current,
        }
    });
    bar_menu::show(ui, button, false, items.into()).map(|chosen| CodeIndent::ALL[chosen])
}

/// RG-671
pub fn show_heights(
    ui: &Ui,
    button: &Response,
    texts: &Texts,
    current: BlockHeight,
) -> Option<BlockHeight> {
    let names = BlockHeight::ALL.map(|height| (height, texts.block_height_name(height)));
    let items = names.iter().map(|(height, name)| {
        let is_current = current == *height;
        let mark = if is_current { icons::CHECK } else { " " };
        Item {
            name,
            text: formatted(ui, &format!("{name}  {mark}"), Style::default()),
            is_current,
        }
    });
    bar_menu::show(ui, button, false, items.collect()).map(|chosen| BlockHeight::ALL[chosen])
}

/// « Lignes visibles : 20 »
pub fn height_label(height: BlockHeight, texts: &Texts) -> String {
    let label = texts.visible_lines(height.lines());
    format!("{label} {}", icons::CARET_DOWN)
}

/// « Tab : 4 »
pub fn indent_label(indent: CodeIndent, texts: &Texts) -> String {
    let size = match indent {
        CodeIndent::Tabulation => icons::ARROW_LINE_RIGHT.to_owned(),
        _ => indent.width().to_string(),
    };
    format!("{} {}", texts.indent_label(&size), icons::CARET_DOWN)
}

/// Ce que montre l'en-tête d'un bloc. RG-378 : un langage inconnu est écrit tel quel.
pub fn label(lines: &Lines, line: usize, texts: &Texts) -> String {
    let line = &lines[outline::block(lines, line).start];
    let written = match line.kind() {
        LineKind::Code(code) => code.language.as_deref(),
        _ => None,
    };
    let known = CodeLanguage::find(written).map(|language| texts.language_name(language));
    let name = known.or(written).unwrap_or_default();
    format!("{name} {}", icons::CARET_DOWN)
}
