//! Styled detail text paired with explicit navigation destinations.

use ratatui::{
    style::{Modifier, Style},
    text::{Line, Span},
};
use std::ops::Range;

use crate::{LinkTarget, Theme, detail_link::DetailLink};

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

    /// Append one row with only its explicit label linked, leaving prefix/suffix plain.
    pub(crate) fn link(&mut self, prefix: &str, label: String, suffix: &str, target: LinkTarget) {
        let start = self.lines.len();
        let text_range = prefix.len()..prefix.len() + label.len();
        self.lines
            .push(Line::from(format!("{prefix}{label}{suffix}")));
        self.links.push(DetailLink {
            rows: start..start + 1,
            fragments: vec![(start, text_range)],
            target,
        });
    }

    /// Wrap text while mapping each link to its full physical row range.
    pub(crate) fn wrap(self, width: usize, theme: &Theme) -> Self {
        let mut lines = Vec::new();
        let mut offsets = Vec::with_capacity(self.lines.len() + 1);
        let mut source_ranges = Vec::new();

        for line in self.lines {
            offsets.push(lines.len());
            let text = line.to_string();

            // No inserted hyphens: every wrapped row is a contiguous slice of the
            // source, allowing exact UTF-8 range mapping even for repeated words.
            let options = textwrap::Options::new(width.max(1))
                .word_splitter(textwrap::WordSplitter::NoHyphenation);
            let mut consumed = 0;
            for part in textwrap::wrap(&text, options) {
                let start = consumed
                    + text[consumed..]
                        .find(part.as_ref())
                        .expect("wrapping without inserted text preserves source slices");
                let end = start + part.len();
                source_ranges.push(start..end);
                lines.push(Line::styled(part.into_owned(), line.style));
                consumed = end;
            }
        }

        offsets.push(lines.len());
        let links: Vec<_> = self
            .links
            .into_iter()
            .map(|link| {
                let mut fragments = Vec::new();
                for (logical_row, text) in link.fragments {
                    let first_row = offsets[logical_row];
                    for (relative_row, source) in source_ranges[first_row..offsets[logical_row + 1]]
                        .iter()
                        .enumerate()
                    {
                        let row = first_row + relative_row;
                        let start = text.start.max(source.start);
                        let end = text.end.min(source.end);
                        if start < end {
                            fragments.push((row, start - source.start..end - source.start));
                        }
                    }
                }
                let rows = fragments.first().zip(fragments.last()).map_or(
                    offsets[link.rows.start]..offsets[link.rows.end],
                    |(first, last)| first.0..last.0 + 1,
                );
                DetailLink {
                    rows,
                    fragments,
                    target: link.target,
                }
            })
            .collect();

        for link in &links {
            let style = theme.link();

            for (row, range) in &link.fragments {
                style_range(&mut lines[*row], range.clone(), style);
            }
        }

        Self { lines, links }
    }

    /// Invert just the selected label fragments, preserving link color and plain surrounding text.
    pub(crate) fn highlight(&mut self, index: usize) {
        if let Some(link) = self.links.get(index) {
            for (row, range) in &link.fragments {
                style_range(
                    &mut self.lines[*row],
                    range.clone(),
                    Style::default().add_modifier(Modifier::REVERSED),
                );
            }
        }
    }
}

/// Patch a byte range while retaining existing span and line-level styling.
fn style_range(line: &mut Line<'static>, range: Range<usize>, style: Style) {
    let mut offset = 0;
    let mut spans = Vec::new();

    for span in &line.spans {
        let end = offset + span.content.len();
        let start = range.start.max(offset);
        let stop = range.end.min(end);

        if start >= stop {
            spans.push(span.clone());
        } else {
            if start > offset {
                spans.push(Span::styled(
                    span.content[..start - offset].to_owned(),
                    span.style,
                ));
            }
            spans.push(Span::styled(
                span.content[start - offset..stop - offset].to_owned(),
                span.style.patch(style),
            ));
            if stop < end {
                spans.push(Span::styled(
                    span.content[stop - offset..].to_owned(),
                    span.style,
                ));
            }
        }
        offset = end;
    }

    line.spans = spans;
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
            "",
            "A long ingredient label".into(),
            "",
            LinkTarget::Ingredient("gin".into()),
        );
        document.link(
            "",
            "https://example.com".into(),
            "",
            LinkTarget::Url("https://example.com".into()),
        );
        let theme = Theme::default();
        let document = document.wrap(10, &theme);

        assert_eq!(document.links.len(), 2);
        assert_eq!(document.links[0].rows, 1..4);
        assert_eq!(
            document.links[0].target,
            LinkTarget::Ingredient("gin".into())
        );
        for line in &document.lines[document.links[0].rows.clone()] {
            assert!(
                line.spans
                    .iter()
                    .all(|span| span.style.fg == theme.link().fg)
            );
            assert!(
                line.spans
                    .iter()
                    .all(|span| span.style.add_modifier.contains(Modifier::BOLD)
                        && !span.style.add_modifier.contains(Modifier::UNDERLINED))
            );
        }
        assert_eq!(
            document.lines[document.links[1].rows.start].spans[0]
                .style
                .fg,
            theme.link().fg
        );
    }

    /// Monochrome links remain identifiable without explicit foreground colors.
    #[test]
    fn monochrome_link_emphasis() {
        let mut document = DetailDocument::plain(vec![]);
        document.link("", "Gin".into(), "", LinkTarget::Ingredient("gin".into()));
        let document = document.wrap(40, &Theme::monochrome());
        assert_eq!(document.lines[0].spans[0].style.fg, None);
        assert!(
            document.lines[0].spans[0]
                .style
                .add_modifier
                .contains(Modifier::BOLD)
        );
    }

    /// Wrapping never colors or inverts bullets, amounts, alternate markers, or metadata.
    #[test]
    fn only_label_text_is_styled_and_highlighted() {
        for color in [false, true] {
            let theme = if color {
                Theme::default()
            } else {
                Theme::monochrome()
            };
            for width in (1..=30).chain([80]) {
                for label in [
                    "Crème de menthe",
                    "界界 Botanicals",
                    "Gin Gin",
                    "https://example.com/a?x=1&y=2",
                    "Cafe\u{301}",
                ] {
                    let mut document = DetailDocument::plain(vec![]);
                    document.link(
                        "• 1 oz or ",
                        label.into(),
                        "; keep this plain · 0.500",
                        LinkTarget::Ingredient("internal-id".into()),
                    );
                    let mut document = document.wrap(width, &theme);
                    document.highlight(0);
                    let mut selected = String::new();

                    for span in document.lines.iter().flat_map(|line| &line.spans) {
                        if span.style.add_modifier.contains(Modifier::REVERSED) {
                            assert!(span.style.add_modifier.contains(Modifier::BOLD));
                            selected.push_str(&span.content);
                        } else {
                            assert!(!span.style.add_modifier.contains(Modifier::BOLD));
                            assert_eq!(span.style.fg, None);
                        }
                        assert!(!span.style.add_modifier.contains(Modifier::UNDERLINED));
                    }
                    let compact = |text: &str| {
                        text.chars()
                            .filter(|c| !c.is_whitespace())
                            .collect::<String>()
                    };
                    assert_eq!(compact(&selected), compact(label), "width {width}, {label}");
                }
            }
        }
    }

    /// Long caveats cannot push a focused short name out of view.
    #[test]
    fn link_scroll_range_excludes_suffix_rows() {
        let mut document = DetailDocument::plain(vec![]);
        document.link(
            "• ",
            "Gin".into(),
            ": a very long caveat that wraps over several rows",
            LinkTarget::Ingredient("gin".into()),
        );
        let document = document.wrap(10, &Theme::monochrome());
        assert_eq!(document.links[0].rows, 0..1);
        assert!(document.lines.len() > 3);
    }
}
