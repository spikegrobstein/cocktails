//! Terminal ownership with explicit cleanup and a drop fallback.

use std::io::{self, Stdout};

use crossterm::{
    cursor::{Hide, Show},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};

use crate::App;

/// An alternate-screen/raw-mode session that restores the terminal on every exit path.
pub(crate) struct TerminalSession {
    /// Ratatui terminal connected to stdout.
    terminal: Terminal<CrosstermBackend<Stdout>>,

    /// Whether drop still needs to restore raw/alternate-screen state.
    active: bool,
}

impl TerminalSession {
    /// Enter raw/alternate-screen mode, rolling back if any setup step fails.
    pub(crate) fn enter() -> io::Result<Self> {
        enable_raw_mode()?;

        if let Err(error) = execute!(io::stdout(), EnterAlternateScreen, Hide) {
            let _ = restore();
            return Err(error);
        }

        match Terminal::new(CrosstermBackend::new(io::stdout())) {
            Ok(terminal) => Ok(Self {
                terminal,
                active: true,
            }),
            Err(error) => {
                let _ = restore();
                Err(error)
            }
        }
    }

    /// Draw one application frame, including handling terminal resizes.
    pub(crate) fn draw(&mut self, app: &mut App) -> io::Result<()> {
        self.terminal.draw(|frame| app.draw(frame))?;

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
    let screen = execute!(io::stdout(), Show, LeaveAlternateScreen);
    let raw = disable_raw_mode();

    screen.and(raw)
}
