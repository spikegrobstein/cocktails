//! Presentation text for scrollable ingredient and recipe views.

use divebar::{Catalog, Ingredient, Inventory, Recipe};

/// Render every meaningful ingredient field, including preparation and caveated substitutions.
pub(crate) fn ingredient(
    catalog: &Catalog,
    ingredient: &Ingredient,
    count: usize,
    include_subtypes: bool,
) -> Vec<String> {
    let scope = if include_subtypes {
        "including subtypes"
    } else {
        "exact uses"
    };
    let mut lines = vec![
        ingredient.name.clone(),
        format!("ID: {}", ingredient.id),
        format!("Drinks: {count} ({scope})"),
    ];

    if let Some(description) = &ingredient.description {
        lines.extend(["".into(), description.clone()]);
    }

    section(&mut lines, "Aliases", ingredient.aliases.iter().cloned());
    section(
        &mut lines,
        "Categories",
        ingredient.parents.iter().map(|id| name(catalog, id)),
    );
    section(&mut lines, "Notes", ingredient.notes.iter().cloned());
    steps(&mut lines, &ingredient.instructions);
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
) -> Vec<String> {
    let mut lines = vec![
        recipe.name.clone(),
        format!("ID: {}", recipe.id),
        "Makes one drink".into(),
    ];

    if let Some(inventory) = inventory {
        lines.push(
            if inventory.can_make(recipe) {
                "Inventory: available"
            } else {
                "Inventory: missing supplies"
            }
            .into(),
        );
    }

    if let Some(description) = &recipe.description {
        lines.extend(["".into(), description.clone()]);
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
    );

    steps(&mut lines, &recipe.instructions);
    section(&mut lines, "Notes", recipe.notes.iter().cloned());
    section(&mut lines, "Sources", recipe.sources.iter().cloned());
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
fn section(lines: &mut Vec<String>, title: &str, values: impl IntoIterator<Item = String>) {
    let values: Vec<_> = values.into_iter().collect();

    if !values.is_empty() {
        lines.extend(["".into(), title.into()]);
        lines.extend(values.into_iter().map(|value| format!("• {value}")));
    }
}

/// Append ordered preparation steps when the record supplies them.
fn steps(lines: &mut Vec<String>, values: &[String]) {
    if !values.is_empty() {
        lines.extend(["".into(), "Instructions".into()]);
        lines.extend(
            values
                .iter()
                .enumerate()
                .map(|(index, value)| format!("{}. {value}", index + 1)),
        );
    }
}
