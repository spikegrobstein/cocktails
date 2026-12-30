//! Built-in palette validity, strict local plugin loading, and serialization.

use divebar_tui::{Colorscheme, ColorschemeError};

/// Palette roles render consistently at every depth without color leaks in monochrome.
#[test]
fn semantic_styles_and_color_depths() {
    use divebar_tui::{ColorDepth, Theme};
    use ratatui::style::{Color, Modifier};

    for scheme in [Colorscheme::tokyonight(), Colorscheme::catppuccin()] {
        let colors = scheme.colors().clone();
        for depth in [
            ColorDepth::Truecolor,
            ColorDepth::Ansi256,
            ColorDepth::Ansi16,
            ColorDepth::Monochrome,
        ] {
            let theme = Theme::new(scheme.clone(), depth);
            assert_eq!(theme.name(), scheme.name());
            assert_eq!(theme.depth(), depth);
            assert!(theme.link().add_modifier.contains(Modifier::BOLD));
            assert!(!theme.link().add_modifier.contains(Modifier::UNDERLINED));
            if depth == ColorDepth::Truecolor {
                assert_ne!(theme.link().fg, theme.accent().fg);
            }
            assert!(theme.title().add_modifier.contains(Modifier::BOLD));
            let styles = [
                theme.base(),
                theme.accent(),
                theme.title(),
                theme.muted(),
                theme.border(false),
                theme.border(true),
                theme.link(),
                theme.selection(),
                theme.success(),
                theme.error(),
            ];

            if depth == ColorDepth::Monochrome {
                assert!(
                    styles
                        .iter()
                        .all(|style| style.fg.is_none() && style.bg.is_none())
                );
                assert!(theme.selection().add_modifier.contains(Modifier::REVERSED));
            } else {
                assert_eq!(theme.base().bg, Some(depth.color(colors.background)));
                assert_eq!(theme.link().fg, Some(depth.color(colors.link)));
                assert_eq!(theme.error().fg, Some(depth.color(colors.error)));
                if depth == ColorDepth::Ansi256 {
                    assert!(
                        styles
                            .iter()
                            .flat_map(|s| [s.fg, s.bg])
                            .flatten()
                            .all(|color| matches!(color, Color::Indexed(_)))
                    );
                }
            }
        }
    }
}

/// Every built-in uses the public plugin format and survives TOML round trips.
#[test]
fn builtin_round_trips() {
    for (name, scheme) in [
        ("tokyonight", Colorscheme::tokyonight()),
        ("catppuccin", Colorscheme::catppuccin()),
    ] {
        assert_eq!(Colorscheme::load(name).unwrap(), scheme);
        let text = toml::to_string(&scheme).unwrap();
        assert_eq!(Colorscheme::from_toml(&text).unwrap(), scheme);
        assert_eq!(toml::from_str::<Colorscheme>(&text).unwrap(), scheme);
        assert!(text.contains("version = 1"));
    }
    assert_eq!(Colorscheme::tokyonight().colors().background.red, 26);
    assert_eq!(Colorscheme::catppuccin().colors().link.blue, 250);
}

/// Independent files load without executing code, and read failures retain their paths.
#[test]
fn local_plugins_and_read_errors() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("custom.toml");
    let text = toml::to_string(&Colorscheme::tokyonight())
        .unwrap()
        .replace("Tokyo Night", "My Scheme");
    std::fs::write(&path, text).unwrap();
    assert_eq!(Colorscheme::load(&path).unwrap().name(), "My Scheme");

    let missing = dir.path().join("missing.toml");
    assert!(
        matches!(Colorscheme::load(&missing), Err(ColorschemeError::Read { path, .. }) if path == missing)
    );
    std::fs::write(&path, [0xff]).unwrap();
    assert!(matches!(
        Colorscheme::load(&path),
        Err(ColorschemeError::Read { .. })
    ));
}

/// Versioning, role spelling, complete palettes, and hex values fail closed.
#[test]
fn invalid_plugins_are_rejected() {
    let base = toml::to_string(&Colorscheme::tokyonight()).unwrap();
    for text in [
        base.replace("version = 1", "version = 2"),
        base.replace("Tokyo Night", ""),
        base.replace("Tokyo Night", "  "),
        base.replace("Tokyo Night", r"Bad\nName"),
        base.replace("background =", "backgroud ="),
        base.replace("background = \"#1a1b26\"\n", ""),
        format!("{base}\nextra = \"#ffffff\""),
        format!("extra = true\n{base}"),
        "not valid TOML".into(),
    ] {
        assert!(Colorscheme::from_toml(&text).is_err(), "{text}");
        assert!(toml::from_str::<Colorscheme>(&text).is_err(), "{text}");
    }
    for value in [
        "red",
        "#123",
        "#000000ff",
        "#zzzzzz",
        " #ffffff",
        "#ＦＦＦＦＦＦ",
    ] {
        assert!(
            Colorscheme::from_toml(&base.replace("#1a1b26", value)).is_err(),
            "{value}"
        );
    }
    assert!(Colorscheme::from_toml(&base.replace("#1a1b26", "#ABCDEF")).is_ok());
}
