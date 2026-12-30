//! Exhaustive cross-file checks without constructing a partially valid catalog.
//!
//! Unreadable or unparsable documents contribute an error and do not stop other
//! files. Parsed records then undergo all independent semantic/reference checks.
//! A syntax-invalid file cannot reliably supply records for those later checks.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use serde::de::DeserializeOwned;

use crate::{
    Catalog, Ingredient, Recipe, ValidationIssue, ValidationReport,
    catalog::{valid_amount, valid_unit, validate_identity},
};

impl Catalog {
    /// Check both source directories and return every independently discoverable error.
    ///
    /// Checks unreadable directories/files, TOML schema, filenames, identities,
    /// duplicates, ambiguous aliases, references, substitution caveats, parent
    /// cycles, ingredient counts, instructions, amounts, and units. Continues
    /// through all files; does not consult inventory or make network requests.
    ///
    /// File counts include unparsable `.toml` entries. Parse-invalid documents
    /// yield one parser diagnostic each; semantic checks apply to parsed records.
    /// Cycles are reported for each affected ingredient, including descendants
    /// blocked by cyclic ancestry. Errors have stable path/message ordering.
    pub fn validate_directories(
        ingredients_directory: impl AsRef<Path>,
        recipes_directory: impl AsRef<Path>,
    ) -> ValidationReport {
        let mut report = ValidationReport::default();

        let ingredients = load_documents::<Ingredient>(
            ingredients_directory.as_ref(),
            &mut report.ingredients,
            &mut report.errors,
        );
        let recipes = load_documents::<Recipe>(
            recipes_directory.as_ref(),
            &mut report.recipes,
            &mut report.errors,
        );

        check_ingredients(&ingredients, &mut report.errors);
        check_recipes(&recipes, &ingredients, &mut report.errors);

        report.errors.sort_by(|left, right| {
            left.path
                .cmp(&right.path)
                .then_with(|| left.message.cmp(&right.message))
        });
        report.errors.dedup();

        report
    }
}

/// Append a diagnostic without aborting the remaining validation pass.
fn issue(errors: &mut Vec<ValidationIssue>, path: &Path, message: impl Into<String>) {
    errors.push(ValidationIssue {
        path: path.to_owned(),
        message: message.into(),
    });
}

/// Read sorted TOML entries, retaining all successfully deserialized records.
fn load_documents<T: DeserializeOwned>(
    directory: &Path,
    count: &mut usize,
    errors: &mut Vec<ValidationIssue>,
) -> Vec<(PathBuf, T)> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) => {
            issue(
                errors,
                directory,
                format!("could not read directory: {error}"),
            );
            return Vec::new();
        }
    };

    let mut paths = Vec::new();

    for entry in entries {
        match entry {
            Ok(entry)
                if entry
                    .path()
                    .extension()
                    .is_some_and(|extension| extension == "toml") =>
            {
                paths.push(entry.path());
            }
            Ok(_) => {}
            Err(error) => issue(errors, directory, format!("could not read entry: {error}")),
        }
    }

    paths.sort();
    *count = paths.len();

    let mut records = Vec::new();

    for path in paths {
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                issue(errors, &path, format!("could not read file: {error}"));
                continue;
            }
        };

        match toml::from_str(&text) {
            Ok(record) => records.push((path, record)),
            Err(error) => issue(errors, &path, format!("could not parse TOML: {error}")),
        }
    }

    records
}

/// Check shared identity, filename, and uniqueness invariants for one entity type.
fn check_identity<'a>(
    path: &Path,
    id: &'a str,
    name: &str,
    seen: &mut HashSet<&'a str>,
    errors: &mut Vec<ValidationIssue>,
) {
    if let Err(error) = validate_identity(id, name) {
        issue(errors, path, error.to_string());
    }

    if path.file_stem().and_then(|stem| stem.to_str()) != Some(id) {
        issue(errors, path, format!("filename must match ID {id:?}"));
    }

    if !seen.insert(id) {
        issue(errors, path, format!("duplicate ID {id:?}"));
    }
}

/// Validate every ingredient's identity, advice, relationships, and normalized names.
fn check_ingredients(ingredients: &[(PathBuf, Ingredient)], errors: &mut Vec<ValidationIssue>) {
    let known: HashSet<_> = ingredients
        .iter()
        .map(|(_, ingredient)| ingredient.id.as_str())
        .collect();
    let mut seen = HashSet::new();
    let mut names: HashMap<String, &str> = HashMap::new();

    for (path, ingredient) in ingredients {
        check_identity(path, &ingredient.id, &ingredient.name, &mut seen, errors);

        for (index, link) in ingredient.store_links.iter().enumerate() {
            for error in link.validation_errors() {
                issue(errors, path, format!("store link {}: {error}", index + 1));
            }
        }

        for name in std::iter::once(&ingredient.id)
            .chain(std::iter::once(&ingredient.name))
            .chain(&ingredient.aliases)
        {
            let normalized = crate::query::normalize(name).replace(' ', "");

            if normalized.is_empty() {
                issue(errors, path, "blank ingredient name or alias");
            } else if let Some(previous) = names.insert(normalized, &ingredient.id)
                && previous != ingredient.id
            {
                issue(
                    errors,
                    path,
                    format!(
                        "ambiguous ingredient name {name:?}: {previous} and {}",
                        ingredient.id
                    ),
                );
            }
        }

        for parent in &ingredient.parents {
            if !known.contains(parent.as_str()) {
                issue(
                    errors,
                    path,
                    format!("unknown parent ingredient {parent:?}"),
                );
            }
        }

        for (index, substitution) in ingredient.substitutions.iter().enumerate() {
            if !known.contains(substitution.ingredient.as_str()) {
                issue(
                    errors,
                    path,
                    format!(
                        "substitution {}: unknown ingredient {:?}",
                        index + 1,
                        substitution.ingredient
                    ),
                );
            }

            if substitution.ingredient == ingredient.id {
                issue(
                    errors,
                    path,
                    format!("substitution {} targets the ingredient itself", index + 1),
                );
            }

            if substitution.notes.trim().is_empty() {
                issue(
                    errors,
                    path,
                    format!("substitution {} has blank notes", index + 1),
                );
            }
        }

        for (field, values) in [
            ("notes", &ingredient.notes),
            ("instructions", &ingredient.instructions),
        ] {
            for (index, value) in values.iter().enumerate() {
                if value.trim().is_empty() {
                    issue(errors, path, format!("{field}[{}] is blank", index + 1));
                }
            }
        }
    }

    check_cycles(ingredients, errors);
}

/// Identify cyclic ancestry iteratively, ignoring already-reported missing parents.
fn check_cycles(ingredients: &[(PathBuf, Ingredient)], errors: &mut Vec<ValidationIssue>) {
    let known: HashSet<_> = ingredients
        .iter()
        .map(|(_, ingredient)| ingredient.id.as_str())
        .collect();
    let mut remaining: HashMap<&str, usize> = HashMap::new();
    let mut children: HashMap<&str, Vec<&str>> = HashMap::new();

    for (_, ingredient) in ingredients {
        // Duplicate IDs are already errors; a single representative keeps the graph consistent.
        if remaining.contains_key(ingredient.id.as_str()) {
            continue;
        }

        let parents: Vec<_> = ingredient
            .parents
            .iter()
            .filter(|parent| known.contains(parent.as_str()))
            .collect();

        remaining.insert(&ingredient.id, parents.len());

        for parent in parents {
            children.entry(parent).or_default().push(&ingredient.id);
        }
    }

    let mut ready: Vec<_> = remaining
        .iter()
        .filter_map(|(&id, &count)| (count == 0).then_some(id))
        .collect();

    while let Some(id) = ready.pop() {
        for child in children.get(id).into_iter().flatten() {
            let count = remaining
                .get_mut(child)
                .expect("graph contains all known children");

            *count -= 1;

            if *count == 0 {
                ready.push(child);
            }
        }
    }

    for (path, ingredient) in ingredients {
        if remaining
            .get(ingredient.id.as_str())
            .is_some_and(|count| *count > 0)
        {
            issue(
                errors,
                path,
                format!(
                    "cyclic parent ancestry affects ingredient {:?}",
                    ingredient.id
                ),
            );
        }
    }
}

/// Validate all recipes and each ingredient/alternative even after earlier field failures.
fn check_recipes(
    recipes: &[(PathBuf, Recipe)],
    ingredients: &[(PathBuf, Ingredient)],
    errors: &mut Vec<ValidationIssue>,
) {
    let known: HashSet<_> = ingredients
        .iter()
        .map(|(_, ingredient)| ingredient.id.as_str())
        .collect();
    let mut seen = HashSet::new();

    for (path, recipe) in recipes {
        check_identity(path, &recipe.id, &recipe.name, &mut seen, errors);

        if !(1..=6).contains(&recipe.ingredients.len()) {
            issue(errors, path, "recipe needs one to six ingredients");
        }

        if recipe.instructions.is_empty() {
            issue(errors, path, "recipe needs instructions");
        }

        for (index, step) in recipe.instructions.iter().enumerate() {
            if step.trim().is_empty() {
                issue(
                    errors,
                    path,
                    format!("instructions[{}] is blank", index + 1),
                );
            }
        }

        for (index, ingredient) in recipe.ingredients.iter().enumerate() {
            if !valid_amount(&ingredient.amount) {
                issue(
                    errors,
                    path,
                    format!(
                        "ingredient {}: invalid decimal amount {:?}",
                        index + 1,
                        ingredient.amount
                    ),
                );
            }

            if !valid_unit(&ingredient.unit) {
                issue(
                    errors,
                    path,
                    format!(
                        "ingredient {}: unknown unit {:?}",
                        index + 1,
                        ingredient.unit
                    ),
                );
            }

            for id in std::iter::once(&ingredient.ingredient).chain(&ingredient.alternatives) {
                if !known.contains(id.as_str()) {
                    issue(
                        errors,
                        path,
                        format!("ingredient {}: unknown ingredient {id}", index + 1),
                    );
                }
            }
        }
    }
}
