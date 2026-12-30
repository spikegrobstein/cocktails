//! Presentation text for scrollable ingredient and recipe views.

use divebar::{Catalog, Ingredient, Inventory, Recipe};
use ratatui::text::Line;

use crate::{LinkTarget, Theme, detail_document::DetailDocument, link_target::web_url};

/// Render user-facing ingredient information without internal catalog IDs.
pub(crate) fn ingredient(
    catalog: &Catalog,
    ingredient: &Ingredient,
    count: usize,
    include_subtypes: bool,
    theme: &Theme,
) -> DetailDocument {
    let scope = if include_subtypes {
        "including subtypes"
    } else {
        "exact uses"
    };
    let mut lines = vec![
        Line::styled(ingredient.name.clone(), theme.title()),
        Line::from(format!("Drinks: {count} ({scope})")),
    ];

    if let Some(description) = &ingredient.description {
        lines.extend(["".into(), description.clone().into()]);
    }

    section(
        &mut lines,
        "Aliases",
        ingredient.aliases.iter().cloned(),
        theme,
    );
    section(&mut lines, "Notes", ingredient.notes.iter().cloned(), theme);
    steps(&mut lines, &ingredient.instructions, theme);

    if count == 0 && !include_subtypes {
        lines.extend(["".into(), "Press c to include category descendants.".into()]);
    }

    let mut document = DetailDocument::plain(lines);
    if !ingredient.parents.is_empty() {
        section_heading(&mut document.lines, "Categories", theme);
        for id in &ingredient.parents {
            document.link(
                "• ",
                name(catalog, id),
                "",
                LinkTarget::Ingredient(id.clone()),
            );
        }
    }

    if !ingredient.substitutions.is_empty() {
        section_heading(
            &mut document.lines,
            "Possible substitutions (not equivalents)",
            theme,
        );
        for substitution in &ingredient.substitutions {
            document.link(
                "• ",
                name(catalog, &substitution.ingredient),
                &format!(": {}", substitution.notes),
                LinkTarget::Ingredient(substitution.ingredient.clone()),
            );
        }
    }

    document
}

/// Render a one-drink recipe, availability, provenance, and related drink names without IDs.
pub(crate) fn recipe(
    catalog: &Catalog,
    recipe: &Recipe,
    inventory: Option<&Inventory>,
    theme: &Theme,
) -> DetailDocument {
    let mut lines = vec![
        Line::styled(recipe.name.clone(), theme.title()),
        Line::styled("Makes one drink", theme.muted()),
    ];

    if let Some(inventory) = inventory {
        let (label, style) = if inventory.can_make(recipe) {
            ("Inventory: available", theme.success())
        } else {
            ("Inventory: missing supplies", theme.error())
        };

        lines.push(Line::styled(label, style));
    }

    if let Some(description) = &recipe.description {
        lines.extend(["".into(), description.clone().into()]);
    }

    let mut document = DetailDocument::plain(lines);
    section_heading(&mut document.lines, "Ingredients", theme);
    for ingredient in &recipe.ingredients {
        let unit = match ingredient.unit.as_str() {
            "fl_oz" => "oz",
            "leaf" => "leaves",
            other => other,
        };
        let preparation = ingredient
            .preparation
            .as_ref()
            .map(|preparation| format!("; {preparation}"))
            .unwrap_or_default();

        document.link(
            &format!("• {} {unit} ", ingredient.amount),
            name(catalog, &ingredient.ingredient),
            &preparation,
            LinkTarget::Ingredient(ingredient.ingredient.clone()),
        );

        for alternative in &ingredient.alternatives {
            document.link(
                "  or ",
                name(catalog, alternative),
                "",
                LinkTarget::Ingredient(alternative.clone()),
            );
        }
    }

    steps(&mut document.lines, &recipe.instructions, theme);
    section(
        &mut document.lines,
        "Notes",
        recipe.notes.iter().cloned(),
        theme,
    );

    if !recipe.sources.is_empty() {
        section_heading(&mut document.lines, "Sources", theme);
        for source in &recipe.sources {
            if let Some(url) = web_url(source) {
                let parsed = url::Url::parse(&url).expect("validated web URL");
                let hostname = parsed.host_str().expect("validated web URL has a host");
                document.link("• ", hostname.to_owned(), "", LinkTarget::Url(url));
            } else {
                document.lines.push(Line::from(format!("• {source}")));
            }
        }
    }

    let similar: Vec<_> = catalog
        .similar_recipes(&recipe.id, catalog.recipes().len())
        .into_iter()
        .filter(|item| inventory.is_none_or(|i| i.can_make(item.recipe)))
        .take(3)
        .collect();

    if !similar.is_empty() {
        section_heading(&mut document.lines, "Similar drinks", theme);
        for item in similar {
            document.link(
                "• ",
                item.recipe.name.clone(),
                "",
                LinkTarget::Recipe(item.recipe.id.clone()),
            );
        }
    }

    document
}

/// Resolve a canonical reference to its display name without silently changing its ID.
fn name(catalog: &Catalog, id: &str) -> String {
    catalog
        .ingredients()
        .iter()
        .find(|ingredient| ingredient.id == id)
        .map_or_else(|| id.to_owned(), |ingredient| ingredient.name.clone())
}

/// Append a nonempty bullet section.
fn section(
    lines: &mut Vec<Line<'static>>,
    title: &str,
    values: impl IntoIterator<Item = String>,
    theme: &Theme,
) {
    let values: Vec<_> = values.into_iter().collect();

    if !values.is_empty() {
        section_heading(lines, title, theme);
        lines.extend(
            values
                .into_iter()
                .map(|value| Line::from(format!("• {value}"))),
        );
    }
}

/// Append a section boundary before plain text or explicitly linked rows.
fn section_heading(lines: &mut Vec<Line<'static>>, title: &str, theme: &Theme) {
    lines.extend(["".into(), Line::styled(title.to_owned(), theme.accent())]);
}

/// Append ordered preparation steps when the record supplies them.
fn steps(lines: &mut Vec<Line<'static>>, values: &[String], theme: &Theme) {
    if !values.is_empty() {
        lines.extend(["".into(), Line::styled("Instructions", theme.accent())]);
        lines.extend(
            values
                .iter()
                .enumerate()
                .map(|(index, value)| Line::from(format!("{}. {value}", index + 1))),
        );
    }
}

#[cfg(test)]
mod tests {
    //! Similarity remains an ordering rule, not extra user-facing metadata.

    use super::*;

    /// Similar drink labels contain only display names, in the library's ranked order.
    #[test]
    fn similar_drinks_show_names_without_scores() {
        let catalog =
            Catalog::from_directory(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
                .unwrap();
        let drink = catalog
            .recipes()
            .iter()
            .find(|drink| drink.id == "negroni")
            .unwrap();
        let expected: Vec<_> = catalog
            .similar_recipes("negroni", 3)
            .iter()
            .map(|item| format!("• {}", item.recipe.name))
            .collect();
        let document = recipe(&catalog, drink, None, &Theme::default());
        let start = document
            .lines
            .iter()
            .position(|line| line.to_string() == "Similar drinks")
            .unwrap()
            + 1;
        let actual: Vec<_> = document.lines[start..]
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(actual, expected);
    }

    /// Repeated hosts stay separate links to the exact source URLs; citations stay plain.
    #[test]
    fn web_sources_show_only_hostnames() {
        let catalog =
            Catalog::from_directory(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
                .unwrap();
        let mut drink = catalog.recipes()[0].clone();
        drink.sources = vec![
            "https://example.com/a".into(),
            "https://example.com/b?q=2#section".into(),
            "Book, page 12".into(),
        ];
        let document = recipe(&catalog, &drink, None, &Theme::default());
        let start = document
            .lines
            .iter()
            .position(|line| line.to_string() == "Sources")
            .unwrap()
            + 1;
        let labels: Vec<_> = document.lines[start..start + 3]
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            labels,
            ["• example.com", "• example.com", "• Book, page 12"]
        );
        let urls: Vec<_> = document
            .links
            .iter()
            .filter_map(|link| match &link.target {
                LinkTarget::Url(url) => Some(url.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(
            urls,
            ["https://example.com/a", "https://example.com/b?q=2#section"]
        );
    }
}
