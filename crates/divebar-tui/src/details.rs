//! Presentation text for scrollable ingredient and recipe views.

use divebar::{Catalog, Ingredient, Inventory, Recipe};
use ratatui::{
    style::{Color, Modifier, Style},
    text::Line,
};

use crate::{LinkTarget, detail_document::DetailDocument, link_target::web_url};

/// Render every meaningful ingredient field, including preparation and caveated substitutions.
pub(crate) fn ingredient(
    catalog: &Catalog,
    ingredient: &Ingredient,
    count: usize,
    include_subtypes: bool,
    color: bool,
) -> DetailDocument {
    let scope = if include_subtypes {
        "including subtypes"
    } else {
        "exact uses"
    };
    let mut lines = vec![
        Line::styled(ingredient.name.clone(), heading(color, Color::Yellow)),
        Line::styled(format!("ID: {}", ingredient.id), tint(color, Color::Gray)),
        Line::from(format!("Drinks: {count} ({scope})")),
    ];

    if let Some(description) = &ingredient.description {
        lines.extend(["".into(), description.clone().into()]);
    }

    section(
        &mut lines,
        "Aliases",
        ingredient.aliases.iter().cloned(),
        color,
    );
    section(&mut lines, "Notes", ingredient.notes.iter().cloned(), color);
    steps(&mut lines, &ingredient.instructions, color);

    if count == 0 && !include_subtypes {
        lines.extend(["".into(), "Press c to include category descendants.".into()]);
    }

    let mut document = DetailDocument::plain(lines);
    if !ingredient.parents.is_empty() {
        section_heading(&mut document.lines, "Categories", color);
        for id in &ingredient.parents {
            document.link(
                format!("• {}", name(catalog, id)),
                LinkTarget::Ingredient(id.clone()),
            );
        }
    }

    if !ingredient.substitutions.is_empty() {
        section_heading(
            &mut document.lines,
            "Possible substitutions (not equivalents)",
            color,
        );
        for substitution in &ingredient.substitutions {
            document.link(
                format!(
                    "• {}: {}",
                    name(catalog, &substitution.ingredient),
                    substitution.notes
                ),
                LinkTarget::Ingredient(substitution.ingredient.clone()),
            );
        }
    }

    document
}

/// Render a complete one-drink recipe, availability, provenance, and compact related drinks.
pub(crate) fn recipe(
    catalog: &Catalog,
    recipe: &Recipe,
    inventory: Option<&Inventory>,
    color: bool,
) -> DetailDocument {
    let mut lines = vec![
        Line::styled(recipe.name.clone(), heading(color, Color::Yellow)),
        Line::styled(format!("ID: {}", recipe.id), tint(color, Color::Gray)),
        Line::styled("Makes one drink", tint(color, Color::Gray)),
    ];

    if let Some(inventory) = inventory {
        let (label, tone) = if inventory.can_make(recipe) {
            ("Inventory: available", Color::Green)
        } else {
            ("Inventory: missing supplies", Color::Red)
        };

        lines.push(Line::styled(label, heading(color, tone)));
    }

    if let Some(description) = &recipe.description {
        lines.extend(["".into(), description.clone().into()]);
    }

    let mut document = DetailDocument::plain(lines);
    section_heading(&mut document.lines, "Ingredients", color);
    for ingredient in &recipe.ingredients {
        let unit = match ingredient.unit.as_str() {
            "fl_oz" => "oz",
            "leaf" => "leaves",
            other => other,
        };
        let mut text = format!(
            "{} {unit} {}",
            ingredient.amount,
            name(catalog, &ingredient.ingredient)
        );

        if let Some(preparation) = &ingredient.preparation {
            text.push_str(&format!("; {preparation}"));
        }

        document.link(
            format!("• {text}"),
            LinkTarget::Ingredient(ingredient.ingredient.clone()),
        );

        for alternative in &ingredient.alternatives {
            document.link(
                format!("  or {}", name(catalog, alternative)),
                LinkTarget::Ingredient(alternative.clone()),
            );
        }
    }

    steps(&mut document.lines, &recipe.instructions, color);
    section(
        &mut document.lines,
        "Notes",
        recipe.notes.iter().cloned(),
        color,
    );

    if !recipe.sources.is_empty() {
        section_heading(&mut document.lines, "Sources", color);
        for source in &recipe.sources {
            if let Some(url) = web_url(source) {
                document.link(format!("• {source}"), LinkTarget::Url(url));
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
        section_heading(&mut document.lines, "Similar drinks", color);
        for item in similar {
            document.link(
                format!(
                    "• {} [{}] · {:.3}",
                    item.recipe.name, item.recipe.id, item.score
                ),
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
    color: bool,
) {
    let values: Vec<_> = values.into_iter().collect();

    if !values.is_empty() {
        section_heading(lines, title, color);
        lines.extend(
            values
                .into_iter()
                .map(|value| Line::from(format!("• {value}"))),
        );
    }
}

/// Append a section boundary before plain text or explicitly linked rows.
fn section_heading(lines: &mut Vec<Line<'static>>, title: &str, color: bool) {
    lines.extend([
        "".into(),
        Line::styled(title.to_owned(), heading(color, Color::Cyan)),
    ]);
}

/// Append ordered preparation steps when the record supplies them.
fn steps(lines: &mut Vec<Line<'static>>, values: &[String], color: bool) {
    if !values.is_empty() {
        lines.extend([
            "".into(),
            Line::styled("Instructions", heading(color, Color::Cyan)),
        ]);
        lines.extend(
            values
                .iter()
                .enumerate()
                .map(|(index, value)| Line::from(format!("{}. {value}", index + 1))),
        );
    }
}

/// Apply semantic color only when the caller enables the colored theme.
fn tint(color: bool, tone: Color) -> Style {
    if color {
        Style::default().fg(tone)
    } else {
        Style::default()
    }
}

/// Keep titles and section/status headings bold even in the monochrome theme.
fn heading(color: bool, tone: Color) -> Style {
    tint(color, tone).add_modifier(Modifier::BOLD)
}
