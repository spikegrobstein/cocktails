//! Unstyled record rendering that preserves ingredient details and instructions.

use divebar::{Catalog, Ingredient, Recipe};
use unicode_width::UnicodeWidthStr;

use super::{
    ingredient_listing::IngredientListing, response::Response, similar_drink::SimilarDrink,
};

/// Unit-label rendering regressions.
#[cfg(test)]
mod tests;

/// Render one command response without ANSI; pretty mode permits Unicode histogram bars.
pub(super) fn render(response: &Response<'_>, catalog: &Catalog, pretty: bool) -> String {
    match response {
        Response::Colorschemes { colorschemes } => {
            let mut lines = vec![format!("Colorschemes ({})", colorschemes.len())];
            lines.extend(colorschemes.iter().map(|scheme| {
                format!(
                    "{} — {}{}",
                    scheme.name,
                    scheme.display_name,
                    if scheme.is_default { " (default)" } else { "" }
                )
            }));
            lines.extend([
                "".into(),
                "Select a name or local TOML file with --colorscheme.".into(),
            ]);
            lines.join("\n")
        }
        Response::Ingredients {
            ingredients,
            histogram,
        } => {
            let mut lines = vec![format!("Ingredients ({})", ingredients.len())];

            if *histogram && !ingredients.is_empty() {
                lines.extend(render_histogram(ingredients, pretty));
            } else {
                lines.extend(
                    ingredients.iter().map(|entry| {
                        format!("{} [{}]", entry.ingredient.name, entry.ingredient.id)
                    }),
                );
            }
            if ingredients.is_empty() {
                lines.push("No ingredients found.".into());
            }

            lines.join("\n")
        }
        Response::Ingredient { ingredient } => render_ingredient(ingredient, catalog),
        Response::Recipes { recipes } => {
            let mut lines = vec![format!("Recipes ({})", recipes.len())];

            lines.extend(recipes.iter().map(|r| format!("{} [{}]", r.name, r.id)));
            if recipes.is_empty() {
                lines.push("No recipes found.".into());
            }

            lines.join("\n")
        }
        Response::Recipe {
            recipe,
            similar,
            available,
        } => {
            let mut text = render_recipe(recipe, catalog);

            if let Some(available) = available {
                text.push_str(if *available {
                    "\n\nInventory: available"
                } else {
                    "\n\nInventory: missing supplies"
                });
            }
            if !similar.is_empty() {
                text.push_str("\n\n");
                text.push_str(&render_similar(similar));
            }

            text
        }
        Response::Similar { recipe, similar } => {
            format!("Related to {}\n\n{}", recipe.name, render_similar(similar))
        }
        Response::Validation {
            valid,
            recipes,
            ingredients,
            errors,
        } => {
            let status = if *valid { "valid" } else { "invalid" };
            let mut lines = vec![
                format!("Catalog {status}"),
                format!("Recipes: {recipes}"),
                format!("Ingredients: {ingredients}"),
            ];

            if !errors.is_empty() {
                lines.extend(["".into(), format!("Errors ({})", errors.len())]);
                lines.extend(
                    errors
                        .iter()
                        .enumerate()
                        .map(|(index, error)| format!("{}. {error}", index + 1)),
                );
            }

            lines.join("\n")
        }
        Response::Overview {
            application,
            version,
            recipes,
            ingredients,
            available_recipes,
            inventory_items,
        } => {
            let mut text =
                format!("{application} {version}\nRecipes: {recipes}\nIngredients: {ingredients}");
            if let (Some(available), Some(items)) = (available_recipes, inventory_items) {
                text.push_str(&format!(
                    "\nAvailable recipes: {available}\nInventory items: {items}"
                ));
            }
            text
        }
    }
}

/// Render aligned label/count/bar columns, accounting for Unicode display widths.
///
/// Counts are right-aligned and every bar starts in the same column. Pretty bars
/// use the remaining 72-column card interior; plain output permits up to 24 cells.
fn render_histogram(ingredients: &[IngredientListing<'_>], pretty: bool) -> Vec<String> {
    let labels: Vec<_> = ingredients
        .iter()
        .map(|entry| format!("{} [{}]", entry.ingredient.name, entry.ingredient.id))
        .collect();

    let label_width = labels
        .iter()
        .map(|label| UnicodeWidthStr::width(label.as_str()))
        .max()
        .unwrap_or(0)
        .max("Ingredient".len());
    let max_count = ingredients
        .iter()
        .filter_map(|entry| entry.recipe_count)
        .max()
        .unwrap_or(0);
    let count_width = max_count.to_string().len().max("Drinks".len());
    let bar_width = if pretty {
        72_usize
            .saturating_sub(label_width + count_width + 6)
            .min(24)
    } else {
        24
    };

    let mut lines = vec![format!(
        "{}{} | {:>count_width$} | Histogram",
        "Ingredient",
        " ".repeat(label_width - "Ingredient".len()),
        "Drinks"
    )];

    for (entry, label) in ingredients.iter().zip(labels) {
        let count = entry.recipe_count.unwrap_or(0);
        let bar =
            if pretty { "█" } else { "#" }.repeat(histogram_width(count, max_count, bar_width));
        let padding = " ".repeat(label_width - UnicodeWidthStr::width(label.as_str()));

        lines.push(
            format!("{label}{padding} | {count:>count_width$} | {bar}")
                .trim_end()
                .to_owned(),
        );
    }

    lines
}

/// Scale a count to a bounded bar length without overflow or division by zero.
fn histogram_width(count: usize, max: usize, width: usize) -> usize {
    ((count as u128 * width as u128).div_ceil(max.max(1) as u128)).min(width as u128) as usize
}

/// Resolve an ingredient reference to its display name, retaining unknown IDs safely.
fn display_name<'a>(catalog: &'a Catalog, id: &'a str) -> &'a str {
    catalog
        .ingredients()
        .iter()
        .find(|i| i.id == id)
        .map_or(id, |i| i.name.as_str())
}

/// Render all recipe fields, measured requirements, local alternatives, and sources.
fn render_recipe(recipe: &Recipe, catalog: &Catalog) -> String {
    let mut lines = vec![
        format!("{} [{}]", recipe.name, recipe.id),
        "Makes one drink.".into(),
    ];
    if let Some(description) = &recipe.description {
        lines.push(description.clone());
    }
    lines.extend(["".into(), "Ingredients".into()]);

    for ingredient in &recipe.ingredients {
        let mut line = format!(
            "- {} {} {}",
            ingredient.amount,
            unit_label(&ingredient.unit, &ingredient.amount),
            display_name(catalog, &ingredient.ingredient)
        );
        if !ingredient.alternatives.is_empty() {
            let alternatives: Vec<_> = ingredient
                .alternatives
                .iter()
                .map(|id| display_name(catalog, id))
                .collect();
            line.push_str(&format!(" (or {})", alternatives.join(", ")));
        }
        if let Some(preparation) = &ingredient.preparation {
            line.push_str(&format!("; {preparation}"));
        }
        lines.push(line);
    }

    append_steps(&mut lines, &recipe.instructions);
    append_list(&mut lines, "Notes", &recipe.notes);
    append_list(&mut lines, "Sources", &recipe.sources);

    lines.join("\n")
}

/// Render ingredient identity, parents, aliases, notes, substitutions, and preparation.
fn render_ingredient(ingredient: &Ingredient, catalog: &Catalog) -> String {
    let mut lines = vec![format!("{} [{}]", ingredient.name, ingredient.id)];

    if let Some(description) = &ingredient.description {
        lines.push(description.clone());
    }
    append_list(&mut lines, "Aliases", &ingredient.aliases);
    let parents: Vec<_> = ingredient
        .parents
        .iter()
        .map(|id| format!("{} [{id}]", display_name(catalog, id)))
        .collect();
    append_list(&mut lines, "Categories", &parents);

    append_list(&mut lines, "Notes", &ingredient.notes);
    if !ingredient.instructions.is_empty() {
        append_steps(&mut lines, &ingredient.instructions);
    }
    let substitutions: Vec<_> = ingredient
        .substitutions
        .iter()
        .map(|s| {
            format!(
                "{} [{}]: {}",
                display_name(catalog, &s.ingredient),
                s.ingredient,
                s.notes
            )
        })
        .collect();
    append_list(
        &mut lines,
        "Possible substitutions (not equivalents)",
        &substitutions,
    );
    lines.join("\n")
}

/// Append ordered preparation steps under a shared instructions heading.
fn append_steps(lines: &mut Vec<String>, steps: &[String]) {
    lines.extend(["".into(), "Instructions".into()]);
    lines.extend(
        steps
            .iter()
            .enumerate()
            .map(|(index, step)| format!("{}. {step}", index + 1)),
    );
}

/// Convert storage unit IDs into readable labels without changing machine output.
fn unit_label<'a>(unit: &'a str, amount: &str) -> &'a str {
    match (unit, amount) {
        ("fl_oz", _) => "oz",
        ("dash", "1") => "dash",
        ("dash", _) => "dashes",
        ("leaf", "1") => "leaf",
        ("leaf", _) => "leaves",
        ("inch", _) => "in",
        ("piece", "1") => "piece",
        ("piece", _) => "pieces",
        _ => unit,
    }
}

/// Append an optional labeled list without emitting empty headings.
fn append_list(lines: &mut Vec<String>, heading: &str, values: &[String]) {
    if !values.is_empty() {
        lines.extend(["".into(), heading.into()]);
        lines.extend(values.iter().map(|value| format!("- {value}")));
    }
}

/// Render recommendation identities/scores and any explicitly requested explanations.
fn render_similar(similar: &[SimilarDrink<'_>]) -> String {
    let mut lines = vec!["Similar drinks".into()];
    if similar.is_empty() {
        lines.push("No related recipes found.".into());
    }
    for item in similar {
        lines.push(format!(
            "- {} [{}] (score {:.3})",
            item.name, item.id, item.score
        ));
        lines.extend(item.reasons.iter().map(|reason| format!("  {reason}")));
    }
    lines.join("\n")
}
