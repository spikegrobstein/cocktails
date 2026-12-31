//! Terminal ownership with explicit cleanup and a drop fallback.

use std::io::{self, Stdout, Write};

use crossterm::{
    cursor::{Hide, Show},
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::{App, osc8, painted_link::PaintedLink};
use unicode_width::UnicodeWidthStr;

/// Shared test output recorder.
#[cfg(test)]
mod recording_writer;

/// An alternate-screen/raw-mode session that restores the terminal on every exit path.
pub(crate) struct TerminalSession {
    /// Ratatui terminal connected to stdout.
    terminal: Terminal<CrosstermBackend<Stdout>>,

    /// Whether drop still needs to restore raw/alternate-screen state.
    active: bool,

    /// Last frame's hostname cells, erased before applying the next cell diff.
    links: Vec<PaintedLink>,
}

impl TerminalSession {
    /// Enter raw/alternate-screen mode, rolling back if any setup step fails.
    pub(crate) fn enter() -> io::Result<Self> {
        enable_raw_mode()?;

        if let Err(error) = execute!(io::stdout(), EnterAlternateScreen, Hide, EnableMouseCapture) {
            let _ = restore();
            return Err(error);
        }

        match Terminal::new(CrosstermBackend::new(io::stdout())) {
            Ok(terminal) => Ok(Self {
                terminal,
                active: true,
                links: Vec::new(),
            }),
            Err(error) => {
                let _ = restore();
                Err(error)
            }
        }
    }

    /// Draw one application frame, including handling terminal resizes.
    pub(crate) fn draw(&mut self, app: &mut App) -> io::Result<()> {
        draw_frame(&mut self.terminal, app, &mut self.links)
    }

    /// Draw inventory checkboxes or the shared ingredient/shopping overlay.
    pub(crate) fn draw_inventory(&mut self, editor: &mut crate::InventoryEditor) -> io::Result<()> {
        if editor.is_info_open() && !editor.is_help_open() {
            let result = self.draw(&mut editor.detail);
            editor.needs_resize = editor.detail.needs_resize;
            return result;
        }
        self.terminal.autoresize()?;
        let area = self.terminal.current_buffer_mut().area;
        osc8::paint(self.terminal.backend_mut(), &self.links, area, false)?;
        self.links.clear();
        self.terminal.draw(|frame| editor.draw(frame))?;
        Ok(())
    }

    /// Explicitly restore terminal state, reporting restoration failures to the caller.
    pub(crate) fn finish(&mut self) -> io::Result<()> {
        let cursor = self.terminal.show_cursor();
        let restoration = restore();

        self.active = cursor.is_err() || restoration.is_err();

        cursor.and(restoration)
    }
}

impl Drop for TerminalSession {
    /// Restore terminal state if normal completion/error handling did not already do so.
    fn drop(&mut self) {
        if self.active {
            let _ = restore();
        }
    }
}

/// Attempt both alternate-screen restoration and raw-mode restoration independently.
fn restore() -> io::Result<()> {
    let links = io::stdout().write_all(osc8::CLOSE);
    let screen = execute!(
        io::stdout(),
        DisableMouseCapture,
        Show,
        LeaveAlternateScreen
    );
    let raw = disable_raw_mode();

    links.and(screen).and(raw)
}

/// Draw ordinary TUI cells, then attach OSC 8 attributes to visible hostname cells.
///
/// Generic writers let tests exercise exactly the bytes emitted to a live terminal.
fn draw_frame<W: Write>(
    terminal: &mut Terminal<CrosstermBackend<W>>,
    app: &mut App,
    links: &mut Vec<PaintedLink>,
) -> io::Result<()> {
    terminal.autoresize()?;
    let area = terminal.current_buffer_mut().area;
    osc8::paint(terminal.backend_mut(), links, area, false)?;
    let completed = terminal.draw(|frame| app.draw(frame))?;
    *links = app
        .screen_links
        .iter()
        .map(|link| PaintedLink {
            url: link.url.clone(),
            cells: {
                let mut cells = Vec::new();
                let mut x = link.x;
                while x < link.x + link.width {
                    let cell = completed.buffer[(x, link.y)].clone();
                    let advance = UnicodeWidthStr::width(cell.symbol()).max(1) as u16;
                    cells.push((x, link.y, cell));
                    x = x.saturating_add(advance);
                }
                while cells
                    .last()
                    .is_some_and(|(_, _, cell)| cell.symbol().trim().is_empty())
                {
                    cells.pop();
                }
                cells
            },
        })
        .collect();
    osc8::paint(terminal.backend_mut(), links, area, true)
}

#[cfg(test)]
mod tests {
    //! Byte-level tests run the actual TUI draw path through a recording backend.

    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::{TerminalOptions, Viewport, layout::Rect};

    use super::recording_writer::RecordingWriter;
    use super::*;
    use crate::detail_target::DetailTarget;

    /// Two recipes deliberately share a hostname but link to different source pages.
    fn app() -> App {
        let ingredient = toml::from_str("id='gin'\nname='Gin'\nstore_search=true\nstore_links=[{name='界 Product',url='https://example.com/product'}]").unwrap();
        let recipes = [("a", "https://example.com/a?q=1#section"),
            ("b", "https://example.com/b")].into_iter().map(|(id, source)| {
            toml::from_str(&format!("id={id:?}\nname={id:?}\ningredients=[{{ingredient='gin',amount='1',unit='fl_oz'}}]\ninstructions=['Stir.']\nsources=[{source:?}]")).unwrap()
        }).collect();
        let mut app = App::new(
            divebar::Catalog::new(vec![ingredient], recipes).unwrap(),
            None,
            false,
        );
        app.visit(DetailTarget::Recipe(0));
        app
    }

    /// A fixed viewport avoids all terminal capability/size queries in unit tests.
    fn terminal() -> (Terminal<CrosstermBackend<RecordingWriter>>, RecordingWriter) {
        let writer = RecordingWriter::default();
        let terminal = Terminal::with_options(
            CrosstermBackend::new(writer.clone()),
            TerminalOptions {
                viewport: Viewport::Fixed(Rect::new(0, 0, 80, 24)),
            },
        )
        .unwrap();
        (terminal, writer)
    }

    /// Independently decode OSC 8 payloads from output bytes, including empty closing markers.
    fn targets(bytes: &[u8]) -> Vec<String> {
        let text = String::from_utf8_lossy(bytes);
        text.split("\x1b]8;;")
            .skip(1)
            .map(|part| {
                part.split_once("\x1b\\")
                    .expect("OSC 8 must use a complete string terminator")
                    .0
                    .to_owned()
            })
            .collect()
    }

    /// A real rendered source emits exact OSC 8 opening/closing bytes around hostname cells.
    #[test]
    fn tui_renders_osc8_escape_codes() {
        let mut app = app();
        let (mut terminal, writer) = terminal();
        let mut links = Vec::new();
        draw_frame(&mut terminal, &mut app, &mut links).unwrap();
        let bytes = writer.take();
        assert!(
            bytes
                .windows(b"\x1b]8;;https://example.com/a?q=1#section\x1b\\".len())
                .any(|window| window == b"\x1b]8;;https://example.com/a?q=1#section\x1b\\")
        );
        let payloads = targets(&bytes);
        assert_eq!(
            payloads
                .iter()
                .filter(|url| !url.is_empty())
                .collect::<Vec<_>>(),
            ["https://example.com/a?q=1#section"]
        );
        assert_eq!(payloads.last().unwrap(), "");
        assert_eq!(links.len(), 1);
        let label: String = links[0]
            .cells
            .iter()
            .map(|(_, _, cell)| cell.symbol())
            .collect();
        assert_eq!(label, "example.com");
        assert!(
            links[0]
                .cells
                .iter()
                .all(|(_, _, cell)| !cell.symbol().contains('\x1b'))
        );
        assert!(
            bytes
                .windows(osc8::CLOSE.len())
                .any(|window| window == osc8::CLOSE)
        );
    }

    /// Unchanged hostname text cannot keep its old destination; overlays have no hidden links.
    #[test]
    fn redraw_updates_destinations_and_clears_overlay_links() {
        let mut app = app();
        let (mut terminal, writer) = terminal();
        let mut links = Vec::new();
        draw_frame(&mut terminal, &mut app, &mut links).unwrap();
        writer.take();
        app.visit(DetailTarget::Recipe(1));
        draw_frame(&mut terminal, &mut app, &mut links).unwrap();
        assert_eq!(
            targets(&writer.take())
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>(),
            ["https://example.com/b"]
        );

        app.handle_key(KeyEvent::new(KeyCode::Char('H'), KeyModifiers::NONE));
        draw_frame(&mut terminal, &mut app, &mut links).unwrap();
        assert!(targets(&writer.take()).iter().all(String::is_empty));
        assert!(links.is_empty());
        app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
        draw_frame(&mut terminal, &mut app, &mut links).unwrap();
        assert!(targets(&writer.take()).contains(&"https://example.com/b".to_owned()));
    }

    /// Even a malformed internal request cannot inject terminal commands through an OSC 8 URL.
    #[test]
    fn osc8_rejects_control_characters_and_non_web_schemes() {
        for url in [
            "https://example.com/\x1b\\bad",
            "javascript:alert(1)",
            "https://example.com/\x07",
        ] {
            let link = PaintedLink {
                url: url.into(),
                cells: Vec::new(),
            };
            let writer = RecordingWriter::default();
            let mut backend = CrosstermBackend::new(writer.clone());
            osc8::paint(&mut backend, &[link], Rect::new(0, 0, 80, 24), true).unwrap();
            assert!(targets(&writer.take()).iter().all(String::is_empty));
        }
    }

    /// Store links use real OSC 8 targets, including wide labels without repainting padding cells.
    #[test]
    fn shopping_links_emit_osc8_and_hide_underlying_sources() {
        let mut app = app();
        app.move_link(false);
        app.handle_key(KeyEvent::new(KeyCode::Char('^'), KeyModifiers::NONE));
        let (mut terminal, writer) = terminal();
        let mut links = Vec::new();
        draw_frame(&mut terminal, &mut app, &mut links).unwrap();
        let payloads = targets(&writer.take());
        assert!(payloads.contains(&"https://example.com/product".to_owned()));
        assert!(payloads.contains(&"https://bevmo.com/search?q=Gin".to_owned()));
        assert!(!payloads.contains(&"https://example.com/a?q=1#section".to_owned()));
        let product = links
            .iter()
            .find(|link| link.url == "https://example.com/product")
            .unwrap();
        let label: String = product
            .cells
            .iter()
            .map(|(_, _, cell)| cell.symbol())
            .collect();
        assert_eq!(label, "界 Product");
        assert_eq!(product.cells[1].0 - product.cells[0].0, 2);
    }
}
