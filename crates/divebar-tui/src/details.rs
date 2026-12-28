//! Presentation text for scrollable ingredient and recipe views.

use divebar::{Catalog, Ingredient, Inventory, Recipe};
use ratatui::{
    style::{Color, Modifier, Style},
    text::Line,
};

/// Render every meaningful ingredient field, including preparation and caveated substitutions.
pub(crate) fn ingredient(
    catalog: &Catalog,
    ingredient: &Ingredient,
    count: usize,
    include_subtypes: bool,
    color: bool,
) -> Vec<Line<'static>> {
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
    section(
        &mut lines,
        "Categories",
        ingredient.parents.iter().map(|id| name(catalog, id)),
        color,
    );
    section(&mut lines, "Notes", ingredient.notes.iter().cloned(), color);
    steps(&mut lines, &ingredient.instructions, color);
    section(
        &mut lines,
        "Possible substitutions (not equivalents)",
        ingredient.substitutions.iter().map(|substitution| {
            format!(
                "{}: {}",
                name(catalog, &substitution.ingredient),
                substitution.notes
            )
        }),
        color,
    );

    if count == 0 && !include_subtypes {
        lines.extend(["".into(), "Press c to include category descendants.".into()]);
    }

    lines
}

/// Render a complete one-drink recipe, availability, provenance, and compact related drinks.
pub(crate) fn recipe(
    catalog: &Catalog,
    recipe: &Recipe,
    inventory: Option<&Inventory>,
    color: bool,
) -> Vec<Line<'static>> {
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

    section(
        &mut lines,
        "Ingredients",
        recipe.ingredients.iter().map(|ingredient| {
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

            if !ingredient.alternatives.is_empty() {
                text.push_str(&format!(
                    " (or {})",
                    ingredient
                        .alternatives
                        .iter()
                        .map(|id| name(catalog, id))
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }

            if let Some(preparation) = &ingredient.preparation {
                text.push_str(&format!("; {preparation}"));
            }

            text
        }),
        color,
    );

    steps(&mut lines, &recipe.instructions, color);
    section(&mut lines, "Notes", recipe.notes.iter().cloned(), color);
    section(&mut lines, "Sources", recipe.sources.iter().cloned(), color);
    section(
        &mut lines,
        "Similar drinks",
        catalog
            .similar_recipes(&recipe.id, catalog.recipes().len())
            .into_iter()
            .filter(|item| inventory.is_none_or(|i| i.can_make(item.recipe)))
            .take(3)
            .map(|item| {
                format!(
                    "{} [{}] · {:.3}",
                    item.recipe.name, item.recipe.id, item.score
                )
            }),
        color,
    );

    lines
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
        lines.extend([
            "".into(),
            Line::styled(title.to_owned(), heading(color, Color::Cyan)),
        ]);
        lines.extend(
            values
                .into_iter()
                .map(|value| Line::from(format!("• {value}"))),
        );
    }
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
