//! Built-in palette validity, strict local plugin loading, and serialization.

use divebar_tui::{Colorscheme, ColorschemeError};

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
