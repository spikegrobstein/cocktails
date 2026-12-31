//! Keyboard-driven ingredient and cocktail browsing, launched by the Divebar CLI.
//!
//! [`App`] separates event handling from rendering so navigation can be tested
//! without a terminal. [`run`] owns raw/alternate-screen lifecycle and rejects
//! redirected input/output before changing terminal settings.
//!
//! [`InventoryEditor`] adds active/partial stock editing with shared ingredient
//! details, shopping links, themes, and terminal restoration.

#![deny(missing_docs)]

use std::io::{self, IsTerminal};

use crossterm::event::{self, Event};
use divebar::{Catalog, Inventory};

/// Application state and keyboard transitions.
mod app;

/// A list's query, sorting, and table selection.
mod browser_list;

/// Checkbox-based inventory generation/editing state.
mod inventory_editor;

/// Inventory editor dialogs and completion states.
mod inventory_phase;

/// Inventory stock/group visibility choices.
mod inventory_view;

/// Built-in and local plugin colorschemes.
mod colorscheme;

/// Versioned colorscheme wire format.
mod colorscheme_definition;

/// Terminal RGB/indexed/ANSI capability and conversion.
mod color_depth;

/// Colorscheme loading errors.
mod colorscheme_error;

/// Semantic colorscheme roles.
mod palette;

/// Visible OSC 8 link regions.
mod screen_link;

/// Completed styled cells for hyperlink repainting.
mod painted_link;

/// Backend-level OSC 8 emission.
mod osc8;

/// Strict hexadecimal RGB values.
mod rgb_color;

/// Human-readable ingredient and recipe text.
mod details;

/// Semantic detail content and wrapping.
mod detail_document;

/// Wrapped locations of navigable links.
mod detail_link;

/// Internal and external link destinations.
mod link_target;

/// Browser modes and focused-list identity.
mod mode;

/// In-session back/forward detail navigation.
mod navigation_history;

/// Full-screen catalog detail overlay state.
mod detail_view;

/// Catalog identities for full-screen navigation.
mod detail_target;

/// Wrapping detail-link focus.
mod link_cursor;

/// Centered recent-visit chooser.
mod recent_modal;

/// Ingredient retailer/product chooser.
mod shopping_modal;

/// Typed mouse actions.
mod mouse_action;

/// One rendered mouse hit region.
mod mouse_region;

/// Typed scrollable pane destinations.
mod scroll_target;

/// Last-rendered pane geometry for wheel routing and paging.
mod scroll_region;

/// Read-only scrollable browser/inventory control reference.
mod help_modal;

/// Structured shortcut/description content for keyboard help.
mod help_section;

/// Shared minimum dimensions and centered resize guidance.
mod viewport;

/// Shared bounded list movement and themed scrollbars.
mod scrolling;

/// Search rollback information.
mod search_session;

/// List ordering choices.
mod sort_order;

/// RAII terminal setup and restoration.
mod terminal;

/// Shared semantic widget styles.
mod theme;

/// Ratatui layout, tables, details, and contextual legends.
mod ui;

pub use app::App;
pub use color_depth::ColorDepth;
pub use colorscheme::Colorscheme;
pub use colorscheme_error::ColorschemeError;
pub use inventory_editor::InventoryEditor;
pub use inventory_phase::InventoryPhase;
pub use inventory_view::InventoryView;
pub use link_target::LinkTarget;
pub use mode::Mode;
pub use palette::Palette;
pub use rgb_color::RgbColor;
pub use sort_order::SortOrder;
pub use theme::Theme;

/// Run the interactive browser until the user quits.
///
/// Colors can be disabled independently of terminal cursor/control sequences.
/// The catalog and optional inventory are loaded by the caller, before raw mode.
///
/// # Errors
///
/// Returns an error for non-terminal stdin/stdout, terminal setup, event reading,
/// rendering, or restoration failures. A drop guard also restores the terminal
/// when unwinding after a panic.
pub fn run(catalog: Catalog, inventory: Option<Inventory>, color: bool) -> io::Result<()> {
    let depth = if color {
        ColorDepth::detect()
    } else {
        ColorDepth::Monochrome
    };
    run_with_theme(
        catalog,
        inventory,
        Theme::new(Colorscheme::tokyonight(), depth),
    )
}

/// Run the browser with an explicit palette and effective terminal color depth.
///
/// Theme files should be loaded before calling this function, so invalid plugins
/// cannot leave the terminal in raw mode.
///
/// # Errors
///
/// Returns terminal setup, event, draw, or restoration errors, including redirected I/O.
pub fn run_with_theme(
    catalog: Catalog,
    inventory: Option<Inventory>,
    theme: Theme,
) -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other(
            "interactive mode requires terminal stdin and stdout; use a subcommand for noninteractive output",
        ));
    }

    let mut app = App::with_theme(catalog, inventory, theme);
    let mut terminal = terminal::TerminalSession::enter()?;

    let result = (|| {
        while !app.should_quit() {
            terminal.draw(&mut app)?;

            loop {
                match event::read()? {
                    Event::Key(key) => {
                        app.handle_key(key);
                        break;
                    }
                    Event::Mouse(mouse) => {
                        if app.handle_mouse(mouse) {
                            break;
                        }
                    }
                    Event::Resize(_, _) => break,
                    _ => {}
                }
            }

            app.open_pending_url_with(webbrowser::open);
        }

        Ok(())
    })();

    let restoration = terminal.finish();

    result.and(restoration)
}

/// Run a prepared inventory editor, restoring the terminal on completion or failure.
///
/// Draft loading and theme validation belong before this entry point. The editor
/// never applies inventory availability to the ingredient catalog.
///
/// # Errors
///
/// Returns errors for redirected stdin/stdout, terminal setup, events, rendering,
/// or restoration. Save failures remain nonfatal notices inside the editor.
pub fn run_inventory(mut editor: InventoryEditor) -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other(
            "inventory mode requires terminal stdin and stdout",
        ));
    }
    let mut terminal = terminal::TerminalSession::enter()?;
    let result = (|| {
        while !editor.should_quit() {
            terminal.draw_inventory(&mut editor)?;
            match event::read()? {
                Event::Key(key) => editor.handle_key(key),
                Event::Mouse(mouse) => {
                    editor.handle_mouse(mouse);
                }
                _ => {}
            }
            editor.detail.open_pending_url_with(webbrowser::open);
        }
        Ok(())
    })();
    let restoration = terminal.finish();
    result.and(restoration)
}
