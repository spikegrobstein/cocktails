//! Export reproducible screenshots of real Ratatui frames without reading private inventory.
//!
//! Run `cargo run -p divebar-tui --example screenshots` from the workspace root.
//! SVGs are written to `docs/screenshots/`; rasterize them to PNG for the README.

use std::{fmt::Write as _, fs, path::Path};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use divebar::{Catalog, InventoryDraft};
use divebar_tui::{App, ColorDepth, Colorscheme, InventoryEditor, Theme};
use ratatui::{
    Terminal,
    backend::TestBackend,
    buffer::Buffer,
    style::{Color, Modifier},
};
use unicode_width::UnicodeWidthStr;

/// Capture the browser, recipe/help modals, and a deliberately synthetic inventory draft.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let catalog = Catalog::from_directory(".")?;
    let theme = Theme::new(Colorscheme::tokyonight(), ColorDepth::Truecolor);
    let mut app = App::with_theme(catalog.clone(), None, theme.clone());
    for _ in 0..app.visible_ingredients().count() {
        if app.selected_ingredient().is_some_and(|i| i.id == "gin") {
            break;
        }
        app.handle_key(key(KeyCode::Down));
    }
    app.handle_key(key(KeyCode::Char('r')));
    let mut terminal = Terminal::new(TestBackend::new(144, 34))?;
    fs::create_dir_all("docs/screenshots")?;
    terminal.draw(|frame| app.draw(frame))?;
    save(
        terminal.backend().buffer(),
        Path::new("docs/screenshots/browser.svg"),
    )?;

    app.handle_key(key(KeyCode::Char('/')));
    for c in "negroni".chars() {
        app.handle_key(key(KeyCode::Char(c)));
    }
    app.handle_key(key(KeyCode::Enter));
    app.handle_key(key(KeyCode::Enter));
    terminal.draw(|frame| app.draw(frame))?;
    save(
        terminal.backend().buffer(),
        Path::new("docs/screenshots/recipe.svg"),
    )?;

    app.handle_key(key(KeyCode::Char('?')));
    terminal.draw(|frame| app.draw(frame))?;
    save(
        terminal.backend().buffer(),
        Path::new("docs/screenshots/help.svg"),
    )?;

    let mut small = Terminal::new(TestBackend::new(72, 18))?;
    small.draw(|frame| app.draw(frame))?;
    save(
        small.backend().buffer(),
        Path::new("docs/screenshots/resize.svg"),
    )?;

    let draft = InventoryDraft::from_text(
        "gin\nlicor-43\nskrewball\nlemon-juice\n# half-and-half\n# coffee-liqueur\n",
        &catalog,
    )?;
    let mut editor = InventoryEditor::with_theme(catalog, "Inventory.txt", draft, theme)?;
    for _ in 0..editor.visible_ingredients().count() {
        if editor
            .current_ingredient()
            .is_some_and(|i| i.id == "half-and-half")
        {
            break;
        }
        editor.handle_key(key(KeyCode::Down));
    }
    terminal.draw(|frame| editor.draw(frame))?;
    save(
        terminal.backend().buffer(),
        Path::new("docs/screenshots/inventory.svg"),
    )?;
    Ok(())
}

/// Construct an ordinary keyboard press without invoking terminal input.
fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// Escape terminal cell text for an SVG text element.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Convert the explicit RGB screenshot palette, with fallbacks for unset cells.
fn color(value: Color, fallback: &str) -> String {
    match value {
        Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        Color::Black => "#000000".to_owned(),
        _ => fallback.to_owned(),
    }
}

/// Serialize the actual rendered cells and styles, not a recreated mock interface.
fn save(buffer: &Buffer, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let width = u32::from(buffer.area.width) * 10 + 24;
    let height = u32::from(buffer.area.height) * 20 + 24;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n<rect width=\"100%\" height=\"100%\" fill=\"#1a1b26\"/>\n<g font-family=\"Menlo,DejaVu Sans Mono,monospace\" font-size=\"16\">\n"
    );
    for y in 0..buffer.area.height {
        let mut x = 0;
        while x < buffer.area.width {
            let cell = &buffer[(x, y)];
            let columns = UnicodeWidthStr::width(cell.symbol()).max(1);
            let mut fg = color(cell.fg, "#c0caf5");
            let mut bg = color(cell.bg, "#1a1b26");
            if cell.modifier.contains(Modifier::REVERSED) {
                std::mem::swap(&mut fg, &mut bg);
            }
            let px = u32::from(x) * 10 + 12;
            let py = u32::from(y) * 20 + 12;
            writeln!(
                svg,
                "<rect x=\"{px}\" y=\"{py}\" width=\"{}\" height=\"20\" fill=\"{bg}\"/>",
                columns * 10
            )?;
            if !cell.symbol().trim().is_empty() {
                writeln!(
                    svg,
                    "<text x=\"{px}\" y=\"{}\" fill=\"{fg}\" font-weight=\"{}\">{}</text>",
                    py + 16,
                    if cell.modifier.contains(Modifier::BOLD) {
                        "bold"
                    } else {
                        "normal"
                    },
                    escape(cell.symbol())
                )?;
            }
            x = x.saturating_add(columns as u16);
        }
    }
    svg.push_str("</g>\n</svg>\n");
    fs::write(path, svg)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! The exporter preserves actual terminal colors and escapes ingredient text.

    use super::*;
    use ratatui::{layout::Rect, style::Style};

    /// XML text escapes and reverse-video colors survive export.
    #[test]
    fn cell_export_preserves_text_and_styles() {
        let mut buffer = Buffer::empty(Rect::new(0, 0, 2, 1));
        buffer[(0, 0)].set_symbol("&").set_style(
            Style::new()
                .fg(Color::Rgb(1, 2, 3))
                .bg(Color::Rgb(4, 5, 6))
                .add_modifier(Modifier::REVERSED),
        );
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("frame.svg");
        save(&buffer, &path).unwrap();
        let text = fs::read_to_string(path).unwrap();
        assert!(text.contains("&amp;"));
        assert!(text.contains("fill=\"#010203\""));
        assert!(text.contains("fill=\"#040506\""));
        assert!(text.contains("width=\"44\" height=\"44\""));
        assert_eq!(escape("<\">"), "&lt;&quot;&gt;");
        assert_eq!(color(Color::Black, "#1a1b26"), "#000000");
    }
}
