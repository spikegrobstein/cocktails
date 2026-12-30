//! OSC 8 attributes applied after Ratatui's ordinary cell diff.
//!
//! Ratatui cells have no hyperlink field. Repaint only visible hostname cells
//! with OSC 8 open/close sequences, preserving their styles through the backend.
//! Old link cells are repainted without OSC 8 before each frame so unchanged text
//! cannot retain a stale URL when a view changes or an overlay covers it.

use std::io::{self, Write};

use crossterm::{
    cursor::{RestorePosition, SavePosition},
    queue,
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    layout::{Position, Rect},
};

use crate::{link_target::web_url, painted_link::PaintedLink};

/// OSC 8's explicit end marker with the standard string terminator.
pub(crate) const CLOSE: &[u8] = b"\x1b]8;;\x1b\\";

/// Repaint cached hostname cells with or without hyperlink attributes.
///
/// Restores the cursor, preserves Ratatui colors/modifiers, skips out-of-bounds
/// cells after resizing, and attempts close markers even when drawing fails.
pub(crate) fn paint<W: Write>(
    backend: &mut CrosstermBackend<W>,
    links: &[PaintedLink],
    area: Rect,
    linked: bool,
) -> io::Result<()> {
    if links.is_empty() {
        return Ok(());
    }
    queue!(backend, SavePosition)?;
    backend.write_all(CLOSE)?;
    let result = (|| {
        for link in links {
            if linked && let Some(url) = web_url(&link.url) {
                write!(backend, "\x1b]8;;{url}\x1b\\")?;
            }
            let drawn = backend.draw(
                link.cells
                    .iter()
                    .filter(|(x, y, _)| area.contains(Position::new(*x, *y)))
                    .map(|(x, y, cell)| (*x, *y, cell)),
            );
            let closed = backend.write_all(CLOSE);
            drawn.and(closed)?;
        }
        Ok(())
    })();
    let closed = backend.write_all(CLOSE);
    let restored = queue!(backend, RestorePosition);
    let flushed = Write::flush(backend);
    result.and(closed).and(restored).and(flushed)
}
