//! Centered product/search chooser, including clipped OSC 8 regions.

use ratatui::{
    Frame,
    layout::Rect,
    style::Modifier,
    text::{Line, Span},
    widgets::{Block, Clear, List, ListItem, Paragraph, Wrap},
};
use unicode_width::UnicodeWidthStr;

use crate::{App, screen_link::ScreenLink};

use super::panel;

/// Draw a store chooser above the unchanged page, using the common link palette.
pub(super) fn draw_shopping(frame: &mut Frame<'_>, area: Rect, bottom: u16, app: &mut App) {
    let Some(menu) = &app.shopping else {
        return;
    };
    app.mouse_regions.clear();
    app.scroll_regions.clear();
    let available_height = area.height.saturating_sub(bottom);
    let width = area.width.saturating_sub(4).min(80);
    let desired_height = u16::try_from(menu.links.len().saturating_add(2))
        .unwrap_or(u16::MAX)
        .max(5);
    let height = available_height
        .saturating_sub(4)
        .min(desired_height)
        .min(18);
    let rect = Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (available_height - height) / 2,
        width,
        height,
    );
    let title = format!(
        "Store links · {}",
        app.catalog.ingredients()[menu.ingredient].name
    );
    frame.render_widget(Clear, rect);
    frame.render_widget(Block::default().style(app.theme.base()), rect);

    if menu.links.is_empty() {
        frame.render_widget(Paragraph::new(
            "Store searching is disabled and no direct links are configured for this ingredient.")
            .wrap(Wrap { trim: true }).block(panel(&title, true, &app.theme)), rect);
        return;
    }

    let items: Vec<_> = menu
        .links
        .iter()
        .enumerate()
        .map(|(index, link)| {
            let style = if menu.state.selected() == Some(index) {
                app.theme.link().add_modifier(Modifier::REVERSED)
            } else {
                app.theme.link()
            };
            ListItem::new(Line::from(Span::styled(link.name.clone(), style)))
        })
        .collect();
    let list = List::new(items)
        .block(panel(&title, true, &app.theme))
        .highlight_symbol("› ");
    let menu = app.shopping.as_mut().expect("shopping menu is open");
    frame.render_stateful_widget(list, rect, &mut menu.state);

    let offset = menu.state.offset();
    for (row, link) in menu
        .links
        .iter()
        .skip(offset)
        .take(usize::from(height.saturating_sub(2)))
        .enumerate()
    {
        let count =
            UnicodeWidthStr::width(link.name.as_str()).min(usize::from(width.saturating_sub(4)));
        if count > 0 {
            app.mouse_regions.push(crate::mouse_region::MouseRegion {
                area: Rect::new(rect.x + 3, rect.y + 1 + row as u16, count as u16, 1),
                action: crate::mouse_action::MouseAction::ShoppingItem {
                    ingredient: menu.ingredient,
                    index: offset + row,
                    url: link.url.clone(),
                },
            });
            app.screen_links.push(ScreenLink {
                x: rect.x + 3,
                y: rect.y + 1 + row as u16,
                width: count as u16,
                url: link.url.clone(),
            });
        }
    }
    let length = menu.links.len();
    let ingredient = menu.ingredient;
    super::scroll_panel(
        frame,
        app,
        crate::scroll_region::ScrollRegion {
            area: rect,
            rows: usize::from(height.saturating_sub(2)),
            target: crate::scroll_target::ScrollTarget::Shopping(ingredient),
        },
        length,
        offset,
    );
}
