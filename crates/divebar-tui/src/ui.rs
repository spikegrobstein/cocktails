//! Responsive Ratatui layouts with explicit focus, bounded detail scrolling, and key legends.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Position, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph, Row, Table},
};
use unicode_width::UnicodeWidthStr;

use crate::{App, Mode, SortOrder, details};

impl App {
    /// Render one frame into any Ratatui backend, including the test backend.
    ///
    /// Small viewports receive resize guidance instead of overlapping columns.
    /// Detail scroll extents are recomputed and clamped on every frame/resize.
    pub fn draw(&mut self, frame: &mut Frame<'_>) {
        let area = frame.area();
        let legend = legend(self);
        let footer_lines = wrapped(&[legend], usize::from(area.width.max(1)));
        let footer_height = u16::try_from(footer_lines.len()).unwrap_or(3).min(3);
        let sections = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(if self.search.is_some() { 3 } else { 0 }),
            Constraint::Length(footer_height),
        ])
        .split(area);

        draw_header(frame, sections[0], self);
        frame.render_widget(
            Paragraph::new(footer_lines).style(accent(self.color)),
            sections[3],
        );

        let minimum_width = if self.modal.is_some() {
            40
        } else if self.mode == Mode::IngredientRecipes {
            90
        } else {
            60
        };

        if area.width < minimum_width || area.height < 10 {
            frame.render_widget(Paragraph::new(format!(
                "Terminal too small. Resize to at least {minimum_width} × 10. Esc goes back; q quits."
            )), sections[1]);

            return;
        }

        if let Some(recipe) = self.modal_recipe() {
            let title = format!("{} [{}] · Esc to close", recipe.name, recipe.id);
            let lines = details::recipe(
                &self.catalog,
                recipe,
                self.effective_inventory(),
                self.color,
            );
            let modal_area = Rect::new(
                area.x,
                area.y,
                area.width,
                area.height.saturating_sub(footer_height),
            );

            frame.render_widget(Clear, modal_area);
            draw_details(frame, modal_area, &title, lines, self);

            return;
        }

        match self.mode {
            Mode::Ingredients => {
                let columns =
                    Layout::horizontal([Constraint::Percentage(38), Constraint::Percentage(62)])
                        .split(sections[1]);

                draw_ingredients(frame, columns[0], self, true);

                let lines = self
                    .selected_ingredient()
                    .map(|ingredient| {
                        let index =
                            self.ingredient_rows[self.ingredients.state.selected().unwrap_or(0)];
                        details::ingredient(
                            &self.catalog,
                            ingredient,
                            self.use_counts[index],
                            self.include_subtypes,
                            self.color,
                        )
                    })
                    .unwrap_or_else(|| {
                        vec![
                            "No ingredients match. Press / to edit or Esc to clear the filter."
                                .into(),
                        ]
                    });

                draw_details(frame, columns[1], "Ingredient details", lines, self);
            }
            Mode::IngredientRecipes => {
                let columns = Layout::horizontal([
                    Constraint::Percentage(26),
                    Constraint::Percentage(32),
                    Constraint::Percentage(42),
                ])
                .split(sections[1]);

                draw_ingredients(frame, columns[0], self, false);
                draw_recipes(frame, columns[1], self);
                let lines = recipe_lines(self);

                draw_details(frame, columns[2], "Recipe details", lines, self);
            }
            Mode::Recipes => {
                let columns =
                    Layout::horizontal([Constraint::Percentage(38), Constraint::Percentage(62)])
                        .split(sections[1]);

                draw_recipes(frame, columns[0], self);
                let lines = recipe_lines(self);

                draw_details(frame, columns[1], "Recipe details", lines, self);
            }
        }

        if self.search.is_some() {
            draw_search(frame, sections[2], self);
        }
    }
}

/// Render mode shortcuts and the active filter/order/inventory status.
fn draw_header(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let current = if app.mode == Mode::Recipes {
        "Recipes"
    } else {
        "Ingredients"
    };
    let order = match (app.sort_order(), app.mode) {
        (SortOrder::Name, _) => "name",
        (SortOrder::Count, Mode::Ingredients) => "drink uses",
        (SortOrder::Count, _) => "ingredient count",
    };
    let direction = if app.is_reversed() {
        "reversed"
    } else {
        "normal"
    };
    let inventory = if app.available_only {
        "available only"
    } else {
        "all supplies"
    };
    let scope = if app.include_subtypes {
        "subtypes on"
    } else {
        "exact uses"
    };
    let query = if app.query().is_empty() {
        String::new()
    } else {
        format!(" · /{}", app.query())
    };

    let header = vec![
        Line::from(vec![
            Span::styled(" DIVEBAR ", accent(app.color).add_modifier(Modifier::BOLD)),
            Span::raw(format!(" 1 Ingredients   2 Recipes   · {current}")),
        ]),
        Line::from(format!(
            " Sort: {order} ({direction}) · {inventory} · {scope}{query}"
        )),
    ];

    frame.render_widget(Paragraph::new(header), area);
}

/// Render a scrollable ingredient/count table with explicit focus styling.
fn draw_ingredients(frame: &mut Frame<'_>, area: Rect, app: &mut App, focused: bool) {
    let rows: Vec<_> = app
        .ingredient_rows
        .iter()
        .map(|&index| {
            Row::new(vec![
                app.catalog.ingredients()[index].name.clone(),
                app.use_counts[index].to_string(),
            ])
        })
        .collect();
    let title = format!(
        "Ingredients ({}){}",
        rows.len(),
        if focused { " · focused" } else { " · pinned" }
    );
    let table = Table::new(rows, [Constraint::Min(4), Constraint::Length(5)])
        .header(Row::new(["Ingredient", "Drinks"]).style(accent(app.color)))
        .block(panel(&title, focused, app.color))
        .row_highlight_style(selection(app.color))
        .highlight_symbol("› ");

    frame.render_stateful_widget(table, area, &mut app.ingredients.state);
}

/// Render the focused global/drill-down recipe list, including ingredient complexity.
fn draw_recipes(frame: &mut Frame<'_>, area: Rect, app: &mut App) {
    let rows: Vec<_> = app
        .active_recipe_rows()
        .iter()
        .map(|&index| {
            let recipe = &app.catalog.recipes()[index];

            Row::new(vec![
                recipe.name.clone(),
                recipe.ingredients.len().to_string(),
            ])
        })
        .collect();
    let title = if app.mode == Mode::IngredientRecipes {
        format!(
            "Recipes for {} ({}) · focused",
            app.selected_ingredient()
                .map_or("ingredient", |ingredient| ingredient.name.as_str()),
            rows.len()
        )
    } else {
        format!("Recipes ({}) · focused", rows.len())
    };
    let table = Table::new(rows, [Constraint::Min(4), Constraint::Length(5)])
        .header(Row::new(["Recipe", "Items"]).style(accent(app.color)))
        .block(panel(&title, true, app.color))
        .row_highlight_style(selection(app.color))
        .highlight_symbol("› ");

    frame.render_stateful_widget(table, area, &mut app.active_browser_mut().state);
}

/// Build current recipe text or actionable guidance for an empty scoped result list.
fn recipe_lines(app: &App) -> Vec<Line<'static>> {
    app.selected_recipe().map(|recipe| details::recipe(&app.catalog, recipe, app.effective_inventory(), app.color))
        .unwrap_or_else(|| vec![
            "No recipes match.".into(),
            "Press / to edit the filter, Esc to clear/go back, or a to toggle loaded inventory.".into(),
        ])
}

/// Wrap complete details into known-length lines and clamp the current viewport.
fn draw_details(
    frame: &mut Frame<'_>,
    area: Rect,
    title: &str,
    lines: Vec<Line<'static>>,
    app: &mut App,
) {
    let width = usize::from(area.width.saturating_sub(2).max(1));
    let height = usize::from(area.height.saturating_sub(2));
    let lines = wrapped_details(lines, width);
    let maximum = u16::try_from(lines.len().saturating_sub(height)).unwrap_or(u16::MAX);

    if let Some(modal) = &mut app.modal {
        modal.max_scroll = maximum;
        modal.scroll = modal.scroll.min(maximum);
    } else {
        app.detail_max_scroll = maximum;
        app.detail_scroll = app.detail_scroll.min(maximum);
    }

    let title = format!("{title} · {}/{}", app.scroll_offset(), maximum);
    let block = panel(&title, false, app.color);
    let text = Paragraph::new(lines)
        .block(block)
        .scroll((app.scroll_offset(), 0));

    frame.render_widget(text, area);
}

/// Wrap semantic detail lines while retaining their styles and exact scroll extents.
///
/// Detail lines use line-level styles; text wrapping never interprets catalog text
/// as markup or guesses whether a user-supplied string is a heading.
fn wrapped_details(lines: Vec<Line<'static>>, width: usize) -> Vec<Line<'static>> {
    lines
        .into_iter()
        .flat_map(|line| {
            let text = line.to_string();
            let style = line.style;

            if text.is_empty() {
                vec![Line::default()]
            } else {
                textwrap::wrap(&text, width.max(1))
                    .into_iter()
                    .map(|part| Line::styled(part.into_owned(), style))
                    .collect()
            }
        })
        .collect()
}

/// Render the editable search field and keep its cursor visible for long Unicode queries.
fn draw_search(frame: &mut Frame<'_>, area: Rect, app: &App) {
    let text = format!("/ {}", app.query());
    let width = UnicodeWidthStr::width(text.as_str());
    let room = usize::from(area.width.saturating_sub(2));
    let offset = width.saturating_sub(room.saturating_sub(1));
    let input = Paragraph::new(text)
        .block(panel(
            "Fuzzy find · names / aliases / substitutions",
            true,
            app.color,
        ))
        .scroll((0, u16::try_from(offset).unwrap_or(u16::MAX)));

    frame.render_widget(input, area);

    if room > 0 && area.height > 2 {
        frame.set_cursor_position(Position::new(
            area.x + 1 + u16::try_from(width.saturating_sub(offset).min(room - 1)).unwrap_or(0),
            area.y + 1,
        ));
    }
}

/// Construct wrapped, unstyled lines before rendering so detail extents are exact.
fn wrapped(lines: &[String], width: usize) -> Vec<Line<'static>> {
    lines
        .iter()
        .flat_map(|line| {
            if line.is_empty() {
                vec![Line::from(String::new())]
            } else {
                textwrap::wrap(line, width.max(1))
                    .into_iter()
                    .map(|part| Line::from(part.into_owned()))
                    .collect()
            }
        })
        .collect()
}

/// Return the footer keys applicable to the current overlay/focus state.
fn legend(app: &App) -> String {
    if app.search.is_some() {
        return "Type Fuzzy find · ↑↓/Ctrl+j/k Select · Enter Apply · Esc Cancel · Ctrl+u Clear · Ctrl+c Quit".into();
    }

    if app.modal.is_some() {
        return "↑↓/j/k / PgUp/PgDn Scroll · Home/End Jump · Esc Close recipe · q Quit".into();
    }

    let mut text = match app.mode {
        Mode::Ingredients => {
            "↑↓/j/k Select · r/→/Enter Recipes · / Search · s Sort · S Reverse · 2 Recipes mode"
                .to_owned()
        }
        Mode::IngredientRecipes => {
            "↑↓/j/k Select recipe · Enter Open · Esc/← Ingredients · / Search · s Sort · S Reverse"
                .to_owned()
        }
        Mode::Recipes => {
            "↑↓/j/k Select · Enter Open · / Search · s Sort · S Reverse · 1 Ingredients mode"
                .to_owned()
        }
    };

    text.push_str(" · PgUp/Dn Details");

    if app.mode != Mode::Recipes {
        text.push_str(" · c Subtypes");
    }
    if app.inventory.is_some() {
        text.push_str(" · a Inventory");
    }

    text.push_str(" · q Quit");

    text
}

/// Build a rounded panel with a stronger border for the focused list/input.
fn panel(title: &str, focused: bool, color: bool) -> Block<'_> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(title)
        .border_style(if focused {
            accent(color).add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        })
}

/// Theme accent that remains readable without foreground colors.
fn accent(color: bool) -> Style {
    if color {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().add_modifier(Modifier::BOLD)
    }
}

/// Distinguish selected rows using either colors or reverse video.
fn selection(color: bool) -> Style {
    if color {
        Style::default()
            .bg(Color::DarkGray)
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().add_modifier(Modifier::REVERSED)
    }
}

#[cfg(test)]
mod tests {
    //! Regression checks for styling across wrapped detail lines.

    use super::*;

    /// Every continuation keeps emphasis; wrapping does not lose text or line count.
    #[test]
    fn detail_wrapping_preserves_style() {
        let style = Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD);
        let lines = wrapped_details(vec![Line::styled("Long ingredient title", style)], 10);

        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|line| line.style == style));
        assert_eq!(
            lines.iter().map(ToString::to_string).collect::<Vec<_>>(),
            ["Long", "ingredient", "title"]
        );
    }
}
