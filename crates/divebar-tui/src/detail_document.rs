//! Styled detail text paired with explicit navigation destinations.

use ratatui::{
    style::{Color, Modifier, Style},
    text::Line,
};

use crate::{LinkTarget, detail_link::DetailLink};

/// Content and ordered focus stops for a detail view.
#[derive(Debug)]
pub(crate) struct DetailDocument {
    /// Text in display order.
    pub(crate) lines: Vec<Line<'static>>,

    /// Links in document order, independent of their wrapped height.
    pub(crate) links: Vec<DetailLink>,
}

impl DetailDocument {
    /// Construct text with no inferred links or markup interpretation.
    pub(crate) fn plain(lines: Vec<Line<'static>>) -> Self {
        Self {
            lines,
            links: Vec::new(),
        }
    }

    /// Append a whole linked row and record its typed destination.
    pub(crate) fn link(&mut self, label: String, target: LinkTarget) {
        let start = self.lines.len();
        self.lines.push(Line::from(label));
        self.links.push(DetailLink {
            rows: start..start + 1,
            target,
        });
    }

    /// Wrap text while mapping each link to its full physical row range.
    pub(crate) fn wrap(self, width: usize, color: bool) -> Self {
        let mut lines = Vec::new();
        let mut offsets = Vec::with_capacity(self.lines.len() + 1);

        for line in self.lines {
            offsets.push(lines.len());
            let text = line.to_string();

            if text.is_empty() {
                lines.push(Line::default());
            } else {
                lines.extend(
                    textwrap::wrap(&text, width.max(1))
                        .into_iter()
                        .map(|part| Line::styled(part.into_owned(), line.style)),
                );
            }
        }

        offsets.push(lines.len());
        let links: Vec<_> = self
            .links
            .into_iter()
            .map(|link| DetailLink {
                rows: offsets[link.rows.start]..offsets[link.rows.end],
                target: link.target,
            })
            .collect();

        for link in &links {
            let tone = match link.target {
                LinkTarget::Url(_) => Color::LightBlue,
                _ => Color::LightMagenta,
            };
            let mut style = Style::default().add_modifier(Modifier::UNDERLINED);
            if color {
                style = style.fg(tone);
            }

            for row in &mut lines[link.rows.clone()] {
                row.style = row.style.patch(style);
            }
        }

        Self { lines, links }
    }
}

#[cfg(test)]
mod tests {
    //! Link metadata survives wrapping without relying on displayed text.

    use super::*;

    /// A multiline label remains one focus stop with correctly colored continuations.
    #[test]
    fn wrapped_links_keep_destinations_and_ranges() {
        let mut document = DetailDocument::plain(vec!["Heading".into()]);
        document.link(
            "A long ingredient label".into(),
            LinkTarget::Ingredient("gin".into()),
        );
        document.link(
            "https://example.com".into(),
            LinkTarget::Url("https://example.com".into()),
        );
        let document = document.wrap(10, true);

        assert_eq!(document.links.len(), 2);
        assert_eq!(document.links[0].rows, 1..4);
        assert_eq!(
            document.links[0].target,
            LinkTarget::Ingredient("gin".into())
        );
        for line in &document.lines[document.links[0].rows.clone()] {
            assert_eq!(line.style.fg, Some(Color::LightMagenta));
            assert!(line.style.add_modifier.contains(Modifier::UNDERLINED));
        }
        assert_eq!(
            document.lines[document.links[1].rows.start].style.fg,
            Some(Color::LightBlue)
        );
    }

    /// Monochrome links remain identifiable without explicit foreground colors.
    #[test]
    fn monochrome_link_emphasis() {
        let mut document = DetailDocument::plain(vec![]);
        document.link("Gin".into(), LinkTarget::Ingredient("gin".into()));
        let document = document.wrap(40, false);
        assert_eq!(document.lines[0].style.fg, None);
        assert!(
            document.lines[0]
                .style
                .add_modifier
                .contains(Modifier::UNDERLINED)
        );
    }
}
