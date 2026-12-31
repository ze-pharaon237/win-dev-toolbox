use super::*;

/// Luminance relative, telle que la définissent les règles d'accessibilité WCAG.
fn luminance(color: Color32) -> f64 {
    let channel = |value: u8| {
        let value = f64::from(value) / 255.0;
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

/// De 1 (même couleur) à 21 (noir sur blanc).
fn contrast(a: Color32, b: Color32) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn contrast_formula_matches_known_values() {
    assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
    assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.01);
}

// RG-39 : tous les rôles sont présents, et chaque fichier a la bonne base.
#[test]
fn built_in_themes_are_complete() {
    assert_eq!(parse(LIGHT_SOURCE).expect("light theme").base, Base::Light);
    assert_eq!(parse(DARK_SOURCE).expect("dark theme").base, Base::Dark);
}

// RG-39 : le contrôle ci-dessus échoue bien sur un thème abîmé.
#[test]
fn a_broken_theme_is_refused() {
    for (from, to) in [
        ("accent = \"#4c8dff\"\n", ""),
        ("#4c8dff", "blue"),
        ("schema = 1", "schema = 2"),
        ("[colors]\n", "[colors]\nunknown = \"#000000\"\n"),
    ] {
        let broken = DARK_SOURCE.replace(from, to);
        assert_ne!(broken, DARK_SOURCE);
        assert!(parse(&broken).is_err(), "{from} -> {to}");
    }
}

// RG-40 : contraste d'au moins 4,5 entre un texte et son fond.
#[test]
fn text_is_readable_in_both_themes() {
    for source in [LIGHT_SOURCE, DARK_SOURCE] {
        let theme = parse(source).expect("built-in theme");
        let c = &theme.colors;
        let mut pairs = vec![("text_on_accent", c.text_on_accent, c.accent)];
        for background in [c.background, c.surface, c.surface_hover] {
            pairs.extend([
                ("text", c.text, background),
                ("text_muted", c.text_muted, background),
                ("success", c.success, background),
                ("warning", c.warning, background),
                ("error", c.error, background),
                ("info", c.info, background),
            ]);
        }
        for (role, text, background) in pairs {
            let ratio = contrast(text, background);
            assert!(ratio >= 4.5, "{} / {role}: {ratio:.2}", theme.name);
        }
    }
}

// RG-331, RG-40 : chaque couleur sur les fonds de l'appli, puis chaque texte sur chaque surlignage
// et sur le fond du code.
#[test]
fn formatted_text_is_readable_in_both_themes() {
    for source in [LIGHT_SOURCE, DARK_SOURCE] {
        let theme = parse(source).expect("built-in theme");
        let (c, t, h) = (&theme.colors, &theme.text_colors, &theme.highlights);
        let backgrounds = [c.background, c.surface, c.surface_hover];
        let highlights = [h.yellow, h.green, h.blue, h.red, theme.code.fill];
        for text in [c.text, t.red, t.orange, t.green, t.blue, t.gray] {
            for background in backgrounds.into_iter().chain(highlights) {
                let ratio = contrast(text, background);
                let pair = format!("{}: {text:?} / {background:?}", theme.name);
                assert!(ratio >= 4.5, "{pair}: {ratio:.2}");
            }
        }
    }
}

// RG-551, RG-40 : le nom d'une gravité sur les fonds de l'appli. RG-553 : ce que la recherche surligne, dont
// l'identifiant, qui a l'aspect d'un lien. Un point et un trait ont toujours un nom à côté ou au survol.
#[test]
fn severities_are_readable_in_both_themes() {
    for source in [LIGHT_SOURCE, DARK_SOURCE] {
        let theme = parse(source).expect("built-in theme");
        let (c, s) = (&theme.colors, &theme.severity);
        let mut pairs = vec![
            (c.info, theme.highlights.yellow),
            (c.text, theme.highlights.yellow),
        ];
        for background in [c.background, c.surface, c.surface_hover] {
            let severities = [s.critical, s.high, s.medium, s.low];
            pairs.extend(severities.map(|color| (color, background)));
        }
        for (text, background) in pairs {
            let ratio = contrast(text, background);
            let pair = format!("{}: {text:?} / {background:?}", theme.name);
            assert!(ratio >= 4.5, "{pair}: {ratio:.2}");
        }
    }
}

// RG-343, RG-40 : le code, sur les fonds de l'appli et sur un résultat de recherche.
#[test]
fn code_is_readable_in_both_themes() {
    for source in [LIGHT_SOURCE, DARK_SOURCE] {
        let theme = parse(source).expect("built-in theme");
        let (c, s) = (&theme.colors, &theme.syntax);
        for text in [
            s.keyword,
            s.text,
            s.number,
            s.comment,
            s.key,
            s.function,
            s.kind,
            // RG-504
            theme.token.header,
            theme.token.content,
            theme.token.signature,
            // RG-541
            theme.vault.header,
        ] {
            for background in [
                c.background,
                c.surface,
                c.surface_hover,
                theme.highlights.yellow,
                theme.code.fill,
            ] {
                let ratio = contrast(text, background);
                let pair = format!("{}: {text:?} / {background:?}", theme.name);
                assert!(ratio >= 4.5, "{pair}: {ratio:.2}");
            }
        }
    }
}

// RG-38 : sans choix, le thème est celui de Windows. Un choix l'emporte ensuite.
#[test]
fn theme_follows_the_system_until_one_is_chosen() {
    let ctx = egui::Context::default();
    install(&ctx);
    select(&ctx, None);
    for system in [egui::Theme::Light, egui::Theme::Dark] {
        let input = egui::RawInput {
            system_theme: Some(system),
            ..Default::default()
        };
        ctx.run_ui(input, |_ui| {}).drop_without_applying_deltas();
        assert_eq!(ctx.theme(), system);
    }
    select(&ctx, Some(ThemeChoice::Light));
    assert_eq!(ctx.theme(), egui::Theme::Light);
}

// RG-582 : dans tous les outils. Plus discrets qu'un texte, sans disparaître.
#[test]
fn line_numbers_are_visible_in_both_themes() {
    let ctx = egui::Context::default();
    install(&ctx);
    for theme in [egui::Theme::Light, egui::Theme::Dark] {
        let visuals = ctx.style_of(theme).visuals.clone();
        let ratio = contrast(line_number(&visuals), visuals.window_fill);
        assert!((3.0..4.5).contains(&ratio), "{theme:?}: {ratio:.2}");
    }
}
