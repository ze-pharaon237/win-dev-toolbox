use super::*;

fn proportional(fonts: &FontDefinitions) -> &[String] {
    &fonts.families[&FontFamily::Proportional]
}

// ADR 0005 : la police de Windows passe devant, les icônes restent disponibles.
#[test]
fn system_font_comes_first_when_present() {
    // N'importe quelle vraie police : elle est mesurée (fix-0005).
    let system = egui_phosphor::Variant::Regular.font_bytes().to_vec();
    let fonts = fonts(Some(Arc::new(system)), None);
    assert_eq!(proportional(&fonts)[..2], [SYSTEM_FONT, ICONS_FONT]);
}

// ADR 0005 : sans la police de Windows, celle de l'exe la remplace.
#[test]
fn built_in_font_is_the_fallback() {
    let fonts = fonts(None, None);
    assert_ne!(proportional(&fonts)[0], ICONS_FONT);
    assert!(!fonts.font_data.contains_key(SYSTEM_FONT));
}

// RG-329 : sans la police grasse de Windows, le gras existe quand même, en police normale. egui
// planterait sur une police inconnue.
#[test]
fn bold_falls_back_to_the_ordinary_font() {
    let without = fonts(None, None);
    assert_eq!(without.families[&bold()], proportional(&without));
    let with = fonts(None, Some(Arc::new(vec![0, 1, 0, 0])));
    assert_eq!(with.families[&bold()][0], SYSTEM_BOLD_FONT);
}

#[test]
fn a_file_that_is_not_a_font_is_refused() {
    assert!(is_truetype(&[0, 1, 0, 0, 42]));
    assert!(!is_truetype(b"text"));
    assert!(!is_truetype(&[]));
}

/// La même police, dont chaque dessin est rouge : les tables « COLR » et « CPAL » sont ajoutées, comme
/// dans Segoe UI Emoji.
fn colored(font: &[u8]) -> Vec<u8> {
    let u16_at = |at: usize| u16::from_be_bytes([font[at], font[at + 1]]);
    let u32_at =
        |at: usize| u32::from_be_bytes([font[at], font[at + 1], font[at + 2], font[at + 3]]);
    let mut tables = Vec::new();
    for index in 0..usize::from(u16_at(4)) {
        let record = 12 + 16 * index;
        let (start, length) = (u32_at(record + 8) as usize, u32_at(record + 12) as usize);
        tables.push((
            font[record..record + 4].to_vec(),
            font[start..start + length].to_vec(),
        ));
    }
    let sizes = tables.iter().find(|(tag, _)| tag == b"maxp");
    let sizes = &sizes.expect("a glyph count").1;
    let count = u16::from_be_bytes([sizes[4], sizes[5]]);

    let mut layers = [0, count].map(u16::to_be_bytes).concat();
    layers.extend(14_u32.to_be_bytes());
    layers.extend((14 + 6 * u32::from(count)).to_be_bytes());
    layers.extend(count.to_be_bytes());
    (0..count).for_each(|glyph| layers.extend([glyph, glyph, 1].map(u16::to_be_bytes).concat()));
    (0..count).for_each(|glyph| layers.extend([glyph, 0].map(u16::to_be_bytes).concat()));
    tables.push((b"COLR".to_vec(), layers));
    let mut palette = [0, 1, 1, 1, 0, 14, 0].map(u16::to_be_bytes).concat();
    palette.extend([0, 0, 255, 255]);
    tables.push((b"CPAL".to_vec(), palette));
    tables.sort();

    let mut file = font[..4].to_vec();
    file.extend(
        [tables.len() as u16, 0, 0, 0]
            .map(u16::to_be_bytes)
            .concat(),
    );
    let mut start = 12 + 16 * tables.len();
    for (tag, content) in &tables {
        file.extend(tag);
        file.extend(
            [0, start as u32, content.len() as u32]
                .map(u32::to_be_bytes)
                .concat(),
        );
        start += content.len().next_multiple_of(4);
    }
    for (_, content) in &tables {
        file.extend(content);
        file.resize(file.len().next_multiple_of(4), 0);
    }
    file
}

// ADR 0037 : sans l'option « color_fonts », les emojis redeviendraient d'une seule couleur.
#[test]
fn a_color_font_is_drawn_in_color() {
    let source = egui_phosphor::Variant::Regular.font_bytes();
    for (bytes, expected) in [(source.to_vec(), false), (colored(source), true)] {
        let mut fonts = FontDefinitions::empty();
        let data = Arc::new(FontData::from_owned(bytes));
        fonts.font_data.insert("test".to_owned(), data);
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            fonts.families.insert(family, vec!["test".to_owned()]);
        }
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts);
        let mut is_color = None;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let icon = egui_phosphor::regular::KEY.to_owned();
            let font = FontId::proportional(20.0);
            let color = ui.visuals().text_color();
            let galley = ui.painter().layout_no_wrap(icon, font, color);
            is_color = Some(galley.rows[0].glyphs[0].is_color);
        });
        // Rien n'est affiché : egui veut le savoir.
        output.textures_delta.clear();
        assert_eq!(is_color, Some(expected));
    }
}

// fix-0005 : autant de place au-dessus d'une icône qu'en dessous, avec la police du texte et la grasse.
#[test]
fn icons_are_centered_in_their_line() {
    use egui_phosphor::regular as icons;

    let ctx = egui::Context::default();
    install(&ctx);
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        // Des dessins symétriques, qui remplissent leur carré.
        for icon in [icons::X, icons::PLUS, icons::CIRCLE, icons::SQUARE] {
            // Assez grand pour ne pas mesurer l'arrondi au pixel.
            let font = FontId::proportional(60.0);
            let color = ui.visuals().text_color();
            let galley = ui.painter().layout_no_wrap(icon.to_owned(), font, color);
            let shift = galley.mesh_bounds.center().y - galley.rect.center().y;
            assert!(shift.abs() < 1.5, "{icon}: {shift}");
        }
    });
    output.textures_delta.clear();
}
