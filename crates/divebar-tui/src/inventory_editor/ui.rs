//! Inventory list, centered contextual legends, and non-click-through dialogs.

use crossterm::event::KeyCode;
use divebar::StockState;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    text::Line,
    widgets::{Block, BorderType, Clear, Paragraph, Row, Table, Wrap},
};

use crate::{InventoryEditor, InventoryPhase, InventoryView};

impl InventoryEditor {
    /// Render the editor into a real or test terminal using shared semantic styles.
    pub fn draw(&mut self, frame: &mut Frame<'_>) {
        self.mouse_rows.clear();
        self.mouse_keys.clear();
        self.list_area = Rect::default();
        self.view_area = Rect::default();
        if let Some(help) = &mut self.help {
            frame.render_widget(
                Block::default().style(self.detail.theme.base()),
                frame.area(),
            );
            help.draw(frame, frame.area(), &self.detail.theme);
            return;
        }
        if self.is_info_open() {
            self.detail.draw(frame);
            return;
        }

        let area = frame.area();
        let theme = self.detail.theme.clone();
        frame.render_widget(Block::default().style(theme.base()), area);
        let items: &[&str] = match self.phase {
            InventoryPhase::Search => &["Type to filter", "↑/↓ move", "Enter accept", "Esc cancel"],
            InventoryPhase::Rename => &["Enter accept", "Esc cancel", "Ctrl+U clear"],
            InventoryPhase::ChooseView => &["↑/↓ choose", "Enter select", "Esc cancel", "? Help"],
            InventoryPhase::ConfirmSave => &[
                "Enter save",
                "n discard",
                "r filename",
                "Esc edit",
                "? Help",
            ],
            InventoryPhase::ConfirmReplace => &["y replace", "n cancel", "r filename", "? Help"],
            _ => &[
                "↑/↓ move",
                "Space/Enter toggle",
                "- partial",
                "/ filter",
                "^ stores",
                "Esc/q finish",
                "? Help",
            ],
        };
        let compact = [
            "↑/↓ move",
            "Space/Enter check",
            "- partial",
            "/ filter",
            "^ stores",
            "Esc/q save",
            "? Help",
        ];
        let legend = crate::ui::split_legend(items, usize::from(area.width))
            .or_else(|| {
                (self.phase == InventoryPhase::Browse)
                    .then(|| crate::ui::split_legend(&compact, usize::from(area.width)))
                    .flatten()
            })
            .unwrap_or_else(|| vec!["Resize terminal for controls".to_owned()]);
        let footer_height = legend.len() as u16;
        let sections = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(if self.phase == InventoryPhase::Search {
                3
            } else {
                1
            }),
            Constraint::Length(u16::from(self.notice.is_some())),
            Constraint::Length(footer_height),
        ])
        .split(area);

        frame.render_widget(
            Paragraph::new(vec![
                Line::from(format!(
                    "Inventory · {} · {} checked · {} partial",
                    self.view.label(),
                    self.selected_count(),
                    self.draft.partial_ids().count()
                )),
                Line::from(self.path.to_string_lossy().into_owned()),
            ])
            .style(theme.title()),
            sections[0],
        );
        frame.render_widget(
            Paragraph::new(legend.into_iter().map(Line::from).collect::<Vec<_>>())
                .centered()
                .style(theme.accent()),
            sections[4],
        );
        if let Some(notice) = &self.notice {
            frame.render_widget(
                Paragraph::new(notice.as_str()).style(theme.error()),
                sections[3],
            );
        }
        if area.width < 40 || area.height < 10 {
            frame.render_widget(
                Paragraph::new("Terminal too small. Resize to at least 40 × 10.")
                    .style(theme.muted()),
                sections[1],
            );
            return;
        }

        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(format!("Ingredients · {} shown", self.rows.len()))
            .border_style(theme.border(self.phase == InventoryPhase::Browse));
        let inner = block.inner(sections[1]);
        self.list_area = sections[1];
        let rows: Vec<_> = self
            .rows
            .iter()
            .map(|&index| {
                let ingredient = &self.catalog.ingredients()[index];
                let marker = match self.stock_state(&ingredient.id) {
                    StockState::InStock => "[x]",
                    StockState::NotInStock => "[ ]",
                    StockState::Partial => "[-]",
                };
                Row::new(vec![marker.to_owned(), ingredient.name.clone()])
            })
            .collect();
        let table = Table::new(rows, [Constraint::Length(4), Constraint::Min(0)])
            .block(block)
            .row_highlight_style(theme.selection());
        frame.render_stateful_widget(table, sections[1], &mut self.browser.state);
        crate::scrolling::draw_bar(
            frame,
            sections[1],
            self.rows.len(),
            self.browser.state.offset(),
            usize::from(inner.height),
            &theme,
        );
        if self.rows.is_empty() {
            frame.render_widget(
                Paragraph::new("No ingredients match.").style(theme.muted()),
                inner,
            );
        }
        for y in 0..inner.height {
            let row = self.browser.state.offset() + usize::from(y);
            if row < self.rows.len() {
                self.mouse_rows
                    .push((Rect::new(inner.x, inner.y + y, inner.width, 1), row));
            }
        }
        let query = format!("/ {}", self.query());
        let search = Paragraph::new(query).style(theme.muted());
        frame.render_widget(
            if self.phase == InventoryPhase::Search {
                search.block(
                    Block::bordered()
                        .title("Filter")
                        .border_style(theme.border(true)),
                )
            } else {
                search
            },
            sections[2],
        );

        if !matches!(
            self.phase,
            InventoryPhase::Browse | InventoryPhase::Search | InventoryPhase::Finished
        ) {
            self.draw_dialog(frame, sections[1]);
        }
    }

    /// Render modal text and explicit clickable actions over a cleared rectangle.
    fn draw_dialog(&mut self, frame: &mut Frame<'_>, available: Rect) {
        let theme = self.detail.theme.clone();
        let (title, body, actions): (&str, String, Vec<(String, KeyCode)>) = match self.phase {
            InventoryPhase::Rename => ("Output filename", self.filename.clone(), vec![]),
            InventoryPhase::ChooseView => (
                "Show ingredients",
                String::new(),
                InventoryView::ALL
                    .iter()
                    .enumerate()
                    .map(|(index, view)| {
                        (
                            format!(
                                "{} {}. {}",
                                if self.view_cursor == index {
                                    "›"
                                } else {
                                    " "
                                },
                                index + 1,
                                view.label()
                            ),
                            KeyCode::Char(char::from(b'1' + index as u8)),
                        )
                    })
                    .collect(),
            ),
            InventoryPhase::ConfirmReplace => (
                "Replace existing file?",
                format!("{} already exists. Replace it?", self.path.display()),
                vec![
                    ("y  Replace".into(), KeyCode::Char('y')),
                    ("n  Cancel".into(), KeyCode::Char('n')),
                    ("r  Change filename".into(), KeyCode::Char('r')),
                ],
            ),
            _ => (
                "Save inventory?",
                format!("Save selections to {}?", self.path.display()),
                vec![
                    ("Enter  Save".into(), KeyCode::Enter),
                    ("n  Discard and quit".into(), KeyCode::Char('n')),
                    ("r  Change filename".into(), KeyCode::Char('r')),
                    ("Esc  Keep editing".into(), KeyCode::Esc),
                ],
            ),
        };
        let width = available.width.min(76);
        let height = available.height.min(12);
        let rect = Rect::new(
            available.x + available.width.saturating_sub(width) / 2,
            available.y + available.height.saturating_sub(height) / 2,
            width,
            height,
        );
        frame.render_widget(Clear, rect);
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(title)
            .style(theme.base())
            .border_style(theme.border(true));
        let inner = block.inner(rect);
        frame.render_widget(block, rect);
        // Keep filenames visible even when too long for one line; no control characters are accepted.
        let body_height = if body.is_empty() {
            0
        } else {
            inner.height.min(3)
        };
        frame.render_widget(
            Paragraph::new(body).wrap(Wrap { trim: false }),
            Rect::new(inner.x, inner.y, inner.width, body_height),
        );
        let offset = if self.phase == InventoryPhase::ChooseView {
            self.view_area = inner;
            let rows = usize::from(inner.height).max(1);
            self.view_offset = self.view_offset.min(6usize.saturating_sub(rows));
            if self.view_cursor < self.view_offset {
                self.view_offset = self.view_cursor;
            } else if self.view_cursor >= self.view_offset + rows {
                self.view_offset = self.view_cursor + 1 - rows;
            }
            self.view_offset
        } else {
            0
        };
        for (index, (text, key)) in actions.into_iter().enumerate().skip(offset) {
            let y = inner.y + body_height + (index - offset) as u16;
            if y >= inner.bottom() {
                break;
            }
            let hit = Rect::new(inner.x, y, inner.width, 1);
            frame.render_widget(
                Paragraph::new(text).style(
                    if self.phase == InventoryPhase::ChooseView && index == self.view_cursor {
                        theme.selection()
                    } else {
                        theme.link()
                    },
                ),
                hit,
            );
            self.mouse_keys.push((hit, key));
        }
        if self.phase == InventoryPhase::ChooseView {
            crate::scrolling::draw_bar(frame, rect, 6, offset, usize::from(inner.height), &theme);
        }
    }
}
