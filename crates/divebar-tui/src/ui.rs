//! Responsive Ratatui layouts with explicit focus, bounded detail scrolling, and key legends.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Position, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Cell, Clear, Paragraph, Row, Table},
};
use unicode_width::UnicodeWidthStr;

use crate::{App, Mode, SortOrder, Theme, detail_document::DetailDocument, details};
use crate::{scroll_region::ScrollRegion, scroll_target::ScrollTarget, scrolling::draw_bar};

/// Centered ingredient store-link chooser.
mod shopping;

use shopping::draw_shopping;

impl App {
    /// Render one frame into any Ratatui backend, including the test backend.
    ///
    /// Small viewports receive resize guidance instead of overlapping columns.
    /// Detail scroll extents are recomputed and clamped on every frame/resize.
    pub fn draw(&mut self, frame: &mut Frame<'_>) {
        self.screen_links.clear();
        self.mouse_regions.clear();
        self.scroll_regions.clear();
        let area = frame.area();
        frame.render_widget(Block::default().style(self.theme.base()), area);
        let footer_lines = legend_lines(self, usize::from(area.width));
        let footer_height = footer_lines.len() as u16;
        let notice_height = u16::from(self.notice.is_some());
        let bottom_height = footer_height + notice_height;
        let sections = Layout::vertical([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(if self.search.is_some() { 3 } else { 0 }),
            Constraint::Length(notice_height),
            Constraint::Length(footer_height),
        ])
        .split(area);

        draw_header(frame, sections[0], self);
        frame.render_widget(
            Paragraph::new(footer_lines)
                .centered()
                .style(self.theme.accent()),
            sections[4],
        );
        if let Some(notice) = &self.notice {
            frame.render_widget(
                Paragraph::new(notice.as_str()).style(self.theme.error()),
                sections[3],
            );
        }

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
            draw_recent(frame, area, bottom_height, self);
            draw_shopping(frame, area, bottom_height, self);

            return;
        }

        if self.modal.is_some() {
            let name = if let Some(recipe) = self.modal_recipe() {
                &recipe.name
            } else {
                let ingredient = self
                    .modal_ingredient()
                    .expect("modal has a catalog destination");
                &ingredient.name
            };
            let title = format!("{name} · Esc to close");
            let lines = self.current_document();
            let modal_area = Rect::new(
                area.x,
                area.y,
                area.width,
                area.height.saturating_sub(bottom_height),
            );

            frame.render_widget(Clear, modal_area);
            frame.render_widget(Block::default().style(self.theme.base()), modal_area);
            draw_details(frame, modal_area, &title, lines, self);
            draw_recent(frame, area, bottom_height, self);
            draw_shopping(frame, area, bottom_height, self);

            return;
        }

        match self.mode {
            Mode::Ingredients => {
                let columns =
                    Layout::horizontal([Constraint::Percentage(38), Constraint::Percentage(62)])
                        .split(sections[1]);

                draw_ingredients(frame, columns[0], self, !self.details_active);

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
                            &self.theme,
                        )
                    })
                    .unwrap_or_else(|| {
                        DetailDocument::plain(vec![
                            "No ingredients match. Press / to edit or Esc to clear the filter."
                                .into(),
                        ])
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

        draw_recent(frame, area, bottom_height, self);
        draw_shopping(frame, area, bottom_height, self);
    }
}

/// Overlay a centered, bounded chooser without disturbing the underlying detail viewport.
fn draw_recent(frame: &mut Frame<'_>, area: Rect, footer_height: u16, app: &mut App) {
    let Some(recent) = &app.recent_modal else {
        return;
    };
    app.mouse_regions.clear();
    app.scroll_regions.clear();
    let available_height = area.height.saturating_sub(footer_height);
    let width = area.width.saturating_sub(4).min(80);
    let desired_height = u16::try_from(recent.items.len().saturating_add(3))
        .unwrap_or(u16::MAX)
        .max(5);
    let height = available_height
        .saturating_sub(4)
        .min(desired_height)
        .min(20);
    let rect = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (available_height - height) / 2,
        width,
        height,
    );
    frame.render_widget(Clear, rect);
    frame.render_widget(Block::default().style(app.theme.base()), rect);

    if recent.items.is_empty() {
        frame.render_widget(
            Paragraph::new("No recently viewed items yet.").block(panel(
                "Recently viewed · Esc to close",
                true,
                &app.theme,
            )),
            rect,
        );
        return;
    }

    let rows: Vec<_> = recent
        .items
        .iter()
        .map(|target| {
            let (kind, name) = match *target {
                crate::detail_target::DetailTarget::Ingredient(index) => {
                    ("Ingredient", app.catalog.ingredients()[index].name.clone())
                }
                crate::detail_target::DetailTarget::Recipe(index) => {
                    ("Recipe", app.catalog.recipes()[index].name.clone())
                }
            };
            Row::new(vec![
                Cell::from(kind).style(app.theme.muted()),
                Cell::from(name).style(app.theme.link()),
            ])
        })
        .collect();
    let table = Table::new(rows, [Constraint::Length(12), Constraint::Min(4)])
        .header(Row::new(["Type", "Item"]).style(app.theme.accent()))
        .block(panel("Recently viewed · newest first", true, &app.theme))
        .row_highlight_style(Style::default().add_modifier(Modifier::REVERSED))
        .highlight_symbol("› ");

    frame.render_stateful_widget(
        table,
        rect,
        &mut app.recent_modal.as_mut().expect("chooser is open").state,
    );
    let menu = app.recent_modal.as_ref().expect("chooser is open");
    let offset = menu.state.offset();
    let length = menu.items.len();
    for (row, &target) in menu
        .items
        .iter()
        .skip(offset)
        .take(usize::from(height.saturating_sub(3)))
        .enumerate()
    {
        app.mouse_regions.push(crate::mouse_region::MouseRegion {
            area: Rect::new(
                rect.x + 1,
                rect.y + 2 + row as u16,
                width.saturating_sub(2),
                1,
            ),
            action: crate::mouse_action::MouseAction::RecentItem {
                index: offset + row,
                target,
            },
        });
    }
    scroll_panel(
        frame,
        app,
        ScrollRegion {
            area: rect,
            rows: usize::from(height.saturating_sub(3)),
            target: ScrollTarget::Recent,
        },
        length,
        offset,
    );
}

/// Render mode shortcuts and the active filter/order/inventory status.
fn draw_header(frame: &mut Frame<'_>, area: Rect, app: &mut App) {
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
        " · subtypes on"
    } else {
        ""
    };
    let query = if app.query().is_empty() {
        String::new()
    } else {
        format!(" · /{}", app.query())
    };
    let used = if app.mode != Mode::Recipes && app.used_only {
        " · with drinks only"
    } else {
        ""
    };

    let top = Rect::new(area.x, area.y, area.width, area.height.min(1));
    frame.render_widget(Block::default().style(app.theme.chrome()), top);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" DIVEBAR ", app.theme.chrome().patch(app.theme.accent())),
            Span::raw(" "),
            Span::styled(" 1 Ingredients ", app.theme.tab(app.mode != Mode::Recipes)),
            Span::raw(" "),
            Span::styled(" 2 Recipes ", app.theme.tab(app.mode == Mode::Recipes)),
        ]))
        .style(app.theme.chrome()),
        top,
    );
    let mut x = area.x.saturating_add(10);
    for (label, mode) in [
        (" 1 Ingredients ", Mode::Ingredients),
        (" 2 Recipes ", Mode::Recipes),
    ] {
        let width = UnicodeWidthStr::width(label) as u16;
        let hit = Rect::new(x, area.y, width, top.height).intersection(top);
        if !hit.is_empty() {
            app.mouse_regions.push(crate::mouse_region::MouseRegion {
                area: hit,
                action: crate::mouse_action::MouseAction::Tab(mode),
            });
        }
        x = x.saturating_add(width + 1);
    }
    if area.height > 1 {
        frame.render_widget(
            Paragraph::new(app.notice.clone().unwrap_or_else(|| {
                format!(" Sort: {order} ({direction}) · {inventory}{scope}{used}{query}")
            })),
            Rect::new(area.x, area.y + 1, area.width, 1),
        );
    }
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
        .header(Row::new(["Ingredient", "Drinks"]).style(app.theme.accent()))
        .block(panel(&title, focused, &app.theme))
        .row_highlight_style(app.theme.selection())
        .highlight_symbol("› ");

    frame.render_stateful_widget(table, area, &mut app.ingredients.state);
    scroll_panel(
        frame,
        app,
        ScrollRegion {
            area,
            rows: usize::from(area.height.saturating_sub(3)),
            target: ScrollTarget::Ingredients,
        },
        app.ingredient_rows.len(),
        app.ingredients.state.offset(),
    );
    for (row, &index) in app
        .ingredient_rows
        .iter()
        .skip(app.ingredients.state.offset())
        .take(usize::from(area.height.saturating_sub(3)))
        .enumerate()
    {
        app.mouse_regions.push(crate::mouse_region::MouseRegion {
            area: Rect::new(
                area.x + 1,
                area.y + 2 + row as u16,
                area.width.saturating_sub(2),
                1,
            ),
            action: crate::mouse_action::MouseAction::Ingredient(index),
        });
    }
}

/// Render the focused global/drill-down recipe list, including ingredient complexity.
fn draw_recipes(frame: &mut Frame<'_>, area: Rect, app: &mut App) {
    let indices = app.active_recipe_rows().to_vec();
    let rows: Vec<_> = indices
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
        .header(Row::new(["Recipe", "Items"]).style(app.theme.accent()))
        .block(panel(&title, true, &app.theme))
        .row_highlight_style(app.theme.selection())
        .highlight_symbol("› ");

    frame.render_stateful_widget(table, area, &mut app.active_browser_mut().state);
    let offset = app.active_browser().state.offset();
    scroll_panel(
        frame,
        app,
        ScrollRegion {
            area,
            rows: usize::from(area.height.saturating_sub(3)),
            target: ScrollTarget::Recipes(app.mode),
        },
        indices.len(),
        offset,
    );
    for (row, &index) in indices
        .iter()
        .skip(offset)
        .take(usize::from(area.height.saturating_sub(3)))
        .enumerate()
    {
        app.mouse_regions.push(crate::mouse_region::MouseRegion {
            area: Rect::new(
                area.x + 1,
                area.y + 2 + row as u16,
                area.width.saturating_sub(2),
                1,
            ),
            action: crate::mouse_action::MouseAction::Recipe(index),
        });
    }
}

/// Build current recipe text or actionable guidance for an empty scoped result list.
fn recipe_lines(app: &App) -> DetailDocument {
    app.selected_recipe().map(|recipe| details::recipe(&app.catalog, recipe, app.effective_inventory(), &app.theme))
        .unwrap_or_else(|| DetailDocument::plain(vec![
            "No recipes match.".into(),
            "Press / to edit the filter, Esc to clear/go back, or a to toggle loaded inventory.".into(),
        ]))
}

/// Wrap complete details into known-length lines and clamp the current viewport.
fn draw_details(
    frame: &mut Frame<'_>,
    area: Rect,
    title: &str,
    document: DetailDocument,
    app: &mut App,
) {
    let width = usize::from(area.width.saturating_sub(2).max(1));
    let height = usize::from(area.height.saturating_sub(2));
    let mut document = document.wrap(width, &app.theme);
    let viewport = (area.width, area.height);
    let resized = app.link_cursor().viewport != Some(viewport);
    let selected = app
        .link_cursor()
        .selected
        .and_then(|index| document.links.get(index))
        .map(|link| link.rows.clone());
    let mut scroll = usize::from(app.scroll_offset());

    if let Some(rows) = &selected {
        document.highlight(
            app.link_cursor()
                .selected
                .expect("selected link is present"),
        );
        if app.link_cursor().reveal || resized {
            if rows.start < scroll || rows.len() >= height {
                scroll = rows.start;
            } else if rows.end > scroll + height {
                scroll = rows.end.saturating_sub(height);
            }
        }
    }
    app.link_cursor_mut().reveal = false;
    app.link_cursor_mut().viewport = Some(viewport);

    let maximum = u16::try_from(document.lines.len().saturating_sub(height)).unwrap_or(u16::MAX);
    let scroll = u16::try_from(scroll).unwrap_or(u16::MAX).min(maximum);

    if let Some(modal) = &mut app.modal {
        modal.max_scroll = maximum;
        modal.scroll = scroll;
    } else {
        app.detail_max_scroll = maximum;
        app.detail_scroll = scroll;
    }

    // An overlay must not leave clickable source regions beneath its cells.
    if app.recent_modal.is_none() && app.shopping.is_none() {
        let owner = app.current_target();
        for (index, link) in document.links.iter().enumerate() {
            for (row, range) in &link.fragments {
                let offset = usize::from(scroll);
                if *row < offset || *row >= offset + height {
                    continue;
                }
                let text = document.lines[*row].to_string();
                let left = UnicodeWidthStr::width(&text[..range.start]);
                let count =
                    UnicodeWidthStr::width(&text[range.clone()]).min(width.saturating_sub(left));
                if count > 0 {
                    let x = area.x + 1 + left as u16;
                    let y = area.y + 1 + (*row - offset) as u16;
                    if let Some(owner) = owner {
                        app.mouse_regions.push(crate::mouse_region::MouseRegion {
                            area: Rect::new(x, y, count as u16, 1),
                            action: crate::mouse_action::MouseAction::DetailLink {
                                owner,
                                index,
                                target: link.target.clone(),
                            },
                        });
                    }
                    if let crate::LinkTarget::Url(url) = &link.target {
                        app.screen_links.push(crate::screen_link::ScreenLink {
                            x,
                            y,
                            width: count as u16,
                            url: url.clone(),
                        });
                    }
                }
            }
        }
    }

    let title = format!("{title} · {}/{}", app.scroll_offset(), maximum);
    let block = panel(
        &title,
        app.details_active || app.modal.is_some(),
        &app.theme,
    );
    let length = document.lines.len();
    let text = Paragraph::new(document.lines)
        .block(block)
        .scroll((app.scroll_offset(), 0));

    frame.render_widget(text, area);
    scroll_panel(
        frame,
        app,
        ScrollRegion {
            area,
            rows: height,
            target: ScrollTarget::Details {
                owner: app.current_target(),
                modal: app.modal.is_some(),
            },
        },
        length,
        usize::from(app.scroll_offset()),
    );
}

/// Draw a right-border scrollbar and retain the exact content height for input routing.
fn scroll_panel(
    frame: &mut Frame<'_>,
    app: &mut App,
    region: ScrollRegion,
    length: usize,
    offset: usize,
) {
    draw_bar(frame, region.area, length, offset, region.rows, &app.theme);
    app.scroll_regions.push(region);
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
            &app.theme,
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

/// Return complete key/action items, with shorter wording for narrow viewports.
///
/// Compact hints omit redundant alternate bindings; no action is omitted.
fn legend_items(app: &App, compact: bool) -> Vec<&'static str> {
    if app.shopping.is_some() {
        return vec!["↑↓/Tab Select", "Enter Open", "Esc Close", "q Quit"];
    }

    if app.recent_modal.is_some() {
        return vec![
            "↑↓/Tab Select",
            "Enter Open",
            "Esc Close",
            "H Close",
            "q Quit",
        ];
    }

    if app.search.is_some() {
        return if compact {
            vec![
                "Type Find",
                "↑↓ Move",
                "Enter Apply",
                "Esc Cancel",
                "Ctrl+u Clear",
                "Ctrl+c Quit",
            ]
        } else {
            vec![
                "Type Fuzzy find",
                "↑↓ Select",
                "Enter Apply",
                "Esc Cancel",
                "Ctrl+u Clear",
                "Ctrl+c Quit",
            ]
        };
    }

    if app.modal.is_some() || app.details_active {
        let mut items = if compact {
            vec![
                "Tab Link", "↵ Open", "Pg Page", "Esc Back", "{} Nav", "H Recent", "q Quit",
            ]
        } else {
            vec![
                "↑↓/Tab Links",
                "Shift+Tab Previous",
                "Enter Open",
                "PgUp/PgDn Page",
                "Home/End Jump",
                "Esc Close recipe",
                "Shift+[/] Back/Forward",
                "H Recently viewed",
                "q Quit",
            ]
        };
        if app.shopping_context().is_some() {
            items.push("^ Stores");
        }
        return items;
    }

    let mut items = match (app.mode, compact) {
        (Mode::Ingredients, false) => vec![
            "↑↓ Select",
            "r/→/Enter Recipes",
            "/ Search",
            "s Sort",
            "S Reverse",
            "2 Recipes mode",
        ],
        (Mode::Ingredients, true) => {
            vec!["↑↓ Move", "r Open", "/ Find", "s Sort", "S Rev", "2 Mode"]
        }
        (Mode::IngredientRecipes, false) => vec![
            "↑↓ Select recipe",
            "Enter Open",
            "Esc/← Ingredients",
            "/ Search",
            "s Sort",
            "S Reverse",
        ],
        (Mode::IngredientRecipes, true) => vec![
            "↑↓ Move",
            "Enter Open",
            "Esc Back",
            "/ Find",
            "s Sort",
            "S Rev",
        ],
        (Mode::Recipes, false) => vec![
            "↑↓ Select",
            "Enter Open",
            "/ Search",
            "s Sort",
            "S Reverse",
            "1 Ingredients mode",
        ],
        (Mode::Recipes, true) => vec![
            "↑↓ Move",
            "Enter Open",
            "/ Find",
            "s Sort",
            "S Rev",
            "1 Mode",
        ],
    };

    if app.mode == Mode::Ingredients {
        items.push(if compact { "f Used" } else { "f With drinks" });
    }

    items.push(if compact {
        "Tab Link"
    } else {
        "Tab Detail links"
    });

    if app.mode != Mode::Recipes {
        items.push("c Subtypes");
    }
    if app.inventory.is_some() {
        items.push(if compact { "a Inv" } else { "a Inventory" });
    }

    if app.shopping_context().is_some() {
        items.push("^ Stores");
    }
    items.push(if compact {
        "H Recent"
    } else {
        "H Recently viewed"
    });
    items.push("q Quit");

    items
}

/// Center one or two rows of whole hints; prefer full wording over compact labels.
fn legend_lines(app: &App, width: usize) -> Vec<Line<'static>> {
    [false, true]
        .into_iter()
        .find_map(|compact| split_legend(&legend_items(app, compact), width))
        .unwrap_or_else(|| {
            vec![if width > 0 {
                "…".into()
            } else {
                String::new()
            }]
        })
        .into_iter()
        .map(Line::from)
        .collect()
}

/// Fit all hints on one row or choose the most balanced valid two-row split.
///
/// Width uses terminal cells, not UTF-8 bytes. Items and their key/action pairs
/// remain indivisible. Returns none when even two rows cannot hold every item.
pub(crate) fn split_legend(items: &[&str], width: usize) -> Option<Vec<String>> {
    let joined = items.join(" · ");

    if UnicodeWidthStr::width(joined.as_str()) <= width {
        return Some(vec![joined]);
    }

    (1..items.len())
        .filter_map(|split| {
            let first = items[..split].join(" · ");
            let second = items[split..].join(" · ");
            let first_width = UnicodeWidthStr::width(first.as_str());
            let second_width = UnicodeWidthStr::width(second.as_str());

            (first_width <= width && second_width <= width)
                .then_some((first_width.abs_diff(second_width), vec![first, second]))
        })
        .min_by_key(|(difference, _)| *difference)
        .map(|(_, lines)| lines)
}

/// Build a rounded panel with a stronger border for the focused list/input.
fn panel<'a>(title: &'a str, focused: bool, theme: &Theme) -> Block<'a> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(title)
        .border_style(theme.border(focused))
}

#[cfg(test)]
mod tests {
    //! Regression checks for styling across wrapped detail lines.

    use super::*;
    use ratatui::style::Color;

    /// Every usable layout fits its full set of hints on at most two unbroken rows.
    #[test]
    fn legends_fit_without_splitting_items() {
        let catalog = divebar::Catalog::new(vec![], vec![]).unwrap();
        let inventory = divebar::Inventory::from_text("", &catalog).unwrap();
        let mut app = App::new(catalog, Some(inventory), false);

        for mode in [Mode::Ingredients, Mode::IngredientRecipes, Mode::Recipes] {
            app.mode = mode;

            for searching in [false, true] {
                app.search = searching.then(|| crate::search_session::SearchSession {
                    query: String::new(),
                    selected_item: None,
                });

                for width in 60..=240 {
                    let lines = legend_lines(&app, width);
                    let text: Vec<_> = lines.iter().map(ToString::to_string).collect();

                    assert!((1..=2).contains(&lines.len()));
                    assert!(
                        text.iter()
                            .all(|line| UnicodeWidthStr::width(line.as_str()) <= width)
                    );
                    assert!(
                        [false, true].into_iter().any(|compact| {
                            text.join(" · ") == legend_items(&app, compact).join(" · ")
                        }),
                        "lost/split hint at width {width}: {text:?}"
                    );
                }
            }
        }

        app.search = None;
        app.modal = Some(crate::detail_view::DetailView {
            target: crate::detail_target::DetailTarget::Recipe(0),
            scroll: 0,
            max_scroll: 0,
            cursor: Default::default(),
        });
        for width in 40..=120 {
            assert!(split_legend(&legend_items(&app, true), width).is_some());
        }
    }

    /// Whole items wrap at boundaries; terminal width includes wide Unicode characters.
    #[test]
    fn legend_split_boundaries() {
        let items = ["j/k Move", "c Subtypes", "q Quit"];
        assert_eq!(split_legend(&items, 30), Some(vec![items.join(" · ")]));
        assert_eq!(
            split_legend(&items, 19),
            Some(vec!["j/k Move".into(), "c Subtypes · q Quit".into()])
        );
        assert!(split_legend(&["c Subtypes"], 9).is_none());
        assert!(split_legend(&["界界", "q Quit"], 3).is_none());
        assert_eq!(
            split_legend(&["界界", "q Quit"], 6),
            Some(vec!["界界".into(), "q Quit".into()])
        );
    }

    /// Contextual store hints still fit whole on two lines, including narrow ingredient modals.
    #[test]
    fn store_hints_fit_real_ingredient_contexts() {
        let ingredient = toml::from_str("id='gin'\nname='Gin'\nstore_search=true").unwrap();
        let catalog = divebar::Catalog::new(vec![ingredient], vec![]).unwrap();
        let inventory = divebar::Inventory::from_text("gin", &catalog).unwrap();
        let mut app = App::new(catalog, Some(inventory), false);
        app.used_only = false;
        app.refresh();
        for width in 60..=160 {
            let lines = legend_lines(&app, width);
            assert!(
                lines
                    .iter()
                    .any(|line| line.to_string().contains("^ Stores")),
                "width {width}"
            );
            assert!(lines.len() <= 2);
        }
        app.visit(crate::detail_target::DetailTarget::Ingredient(0));
        for width in 40..=160 {
            let lines = legend_lines(&app, width);
            assert!(
                lines
                    .iter()
                    .any(|line| line.to_string().contains("^ Stores")),
                "width {width}"
            );
            assert!(lines.len() <= 2);
        }
    }

    /// Vim aliases work silently; legends advertise the primary, discoverable keys.
    #[test]
    fn legends_do_not_advertise_vim_aliases() {
        let mut app = App::new(divebar::Catalog::new(vec![], vec![]).unwrap(), None, false);
        for mode in [Mode::Ingredients, Mode::IngredientRecipes, Mode::Recipes] {
            app.mode = mode;
            for compact in [false, true] {
                let text = legend_items(&app, compact).join(" · ");
                for alias in ["j/k", "h/l", "Ctrl+j", "Ctrl+k", "Ctrl+h", "Ctrl+l"] {
                    assert!(!text.contains(alias), "{text}");
                }
            }
        }
    }

    /// Every continuation keeps emphasis; wrapping does not lose text or line count.
    #[test]
    fn detail_wrapping_preserves_style() {
        let style = Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD);
        let lines = DetailDocument::plain(vec![Line::styled("Long ingredient title", style)])
            .wrap(10, &Theme::default())
            .lines;

        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|line| line.style == style));
        assert_eq!(
            lines.iter().map(ToString::to_string).collect::<Vec<_>>(),
            ["Long", "ingredient", "title"]
        );
    }
}
