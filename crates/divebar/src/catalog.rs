//! Deterministic catalog loading, semantic validation, and exact-ID recipe indexing.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
};

use serde::de::DeserializeOwned;

use crate::{CatalogError, Ingredient, Recipe};

/// A validated catalog with an ingredient-ID-to-recipe index.
///
/// Lists are private and exposed as slices so callers cannot invalidate the index.
/// The base index uses exact IDs, including explicit recipe alternatives. Separate
/// query methods resolve aliases or explicitly expand categories; substitutions
/// never expand exact ingredient lookups.
#[derive(Debug, Clone)]
pub struct Catalog {
    /// Ingredient definitions in caller-supplied or filename-sorted load order.
    ingredients: Vec<Ingredient>,

    /// Recipes in caller-supplied or filename-sorted load order.
    recipes: Vec<Recipe>,

    /// Exact ingredient IDs mapped to unique recipe positions in recipe order.
    ingredient_index: HashMap<String, Vec<usize>>,
}

impl Catalog {
    /// Validate supplied records and construct the ingredient-to-recipe index.
    ///
    /// Preserves input order. Primary ingredients and explicit recipe alternatives
    /// both contribute to the index; repeated occurrences contribute only once.
    ///
    /// # Errors
    ///
    /// Returns [`CatalogError::InvalidData`] for invalid IDs or blank names,
    /// duplicate IDs within an entity type, ambiguous normalized ingredient names,
    /// blank aliases/ingredient advice, invalid substitutions, dangling references,
    /// cyclic parent relationships, recipe ingredient counts outside one to six,
    /// missing/blank instructions, invalid decimal amounts, or unsupported units.
    pub fn new(ingredients: Vec<Ingredient>, recipes: Vec<Recipe>) -> Result<Self, CatalogError> {
        let mut ingredient_ids = HashSet::new();

        for ingredient in &ingredients {
            validate_identity(&ingredient.id, &ingredient.name)?;
            for (index, link) in ingredient.store_links.iter().enumerate() {
                if let Some(error) = link.validation_errors().first() {
                    return invalid(format!(
                        "ingredient {} store link {}: {error}",
                        ingredient.id,
                        index + 1
                    ));
                }
            }
            if !ingredient_ids.insert(ingredient.id.as_str()) {
                return invalid(format!("duplicate ingredient ID: {}", ingredient.id));
            }
        }
        validate_ingredient_names(&ingredients)?;

        for ingredient in &ingredients {
            for target in ingredient
                .parents
                .iter()
                .chain(ingredient.substitutions.iter().map(|s| &s.ingredient))
            {
                if !ingredient_ids.contains(target.as_str()) {
                    return invalid(format!(
                        "ingredient {} references unknown ingredient {target}",
                        ingredient.id
                    ));
                }
            }
        }
        validate_parent_graph(&ingredients)?;

        let mut recipe_ids = HashSet::new();
        let mut ingredient_index: HashMap<String, Vec<usize>> = HashMap::new();

        for (position, recipe) in recipes.iter().enumerate() {
            validate_identity(&recipe.id, &recipe.name)?;

            if !recipe_ids.insert(recipe.id.as_str()) {
                return invalid(format!("duplicate recipe ID: {}", recipe.id));
            }

            if recipe.ingredients.is_empty()
                || recipe.ingredients.len() > 6
                || recipe.instructions.is_empty()
                || recipe
                    .instructions
                    .iter()
                    .any(|step| step.trim().is_empty())
            {
                return invalid(format!(
                    "recipe {} needs one to six ingredients and nonblank instructions",
                    recipe.id
                ));
            }
            let mut indexed = HashSet::new();

            for item in &recipe.ingredients {
                if !valid_amount(&item.amount) {
                    return invalid(format!(
                        "recipe {} has invalid decimal amount {:?}",
                        recipe.id, item.amount
                    ));
                }
                if !valid_unit(&item.unit) {
                    return invalid(format!(
                        "recipe {} has unknown unit {:?}",
                        recipe.id, item.unit
                    ));
                }
                for id in std::iter::once(&item.ingredient).chain(&item.alternatives) {
                    if !ingredient_ids.contains(id.as_str()) {
                        return invalid(format!(
                            "recipe {} references unknown ingredient {id}",
                            recipe.id
                        ));
                    }
                    if indexed.insert(id.as_str()) {
                        ingredient_index
                            .entry(id.clone())
                            .or_default()
                            .push(position);
                    }
                }
            }
        }

        Ok(Self {
            ingredients,
            recipes,
            ingredient_index,
        })
    }

    /// Read `ingredients/*.toml` and `recipes/*.toml` under a repository/data root.
    /// Files are loaded in filename order for deterministic search results.
    ///
    /// Non-TOML entries are ignored. Each document's ID must match its filename.
    ///
    /// # Errors
    ///
    /// Returns [`CatalogError::Read`] for filesystem failures,
    /// [`CatalogError::Parse`] for invalid TOML or unknown/missing fields, and
    /// [`CatalogError::InvalidData`] for filename mismatches or invalid records.
    pub fn from_directory(root: impl AsRef<Path>) -> Result<Self, CatalogError> {
        let root = root.as_ref();
        Self::from_directories(root.join("ingredients"), root.join("recipes"))
    }

    /// Load independently configured ingredient and recipe directories.
    ///
    /// Relative paths are interpreted by the filesystem against the process's
    /// current working directory, not relative to either other directory.
    ///
    /// # Errors
    ///
    /// Returns the same filesystem, parsing, filename, and semantic validation
    /// errors as [`Self::from_directory`].
    pub fn from_directories(
        ingredients_directory: impl AsRef<Path>,
        recipes_directory: impl AsRef<Path>,
    ) -> Result<Self, CatalogError> {
        let ingredients = load_directory::<Ingredient>(ingredients_directory.as_ref(), |i| &i.id)?;
        let recipes = load_directory::<Recipe>(recipes_directory.as_ref(), |r| &r.id)?;
        Self::new(ingredients, recipes)
    }

    /// Borrow all ingredient definitions without permitting index-invalidating edits.
    pub fn ingredients(&self) -> &[Ingredient] {
        &self.ingredients
    }

    /// Borrow all recipes in the catalog's stable input or load order.
    pub fn recipes(&self) -> &[Recipe] {
        &self.recipes
    }

    /// Find drinks by exact ingredient ID, including recipe-approved alternatives.
    /// Unknown IDs return an empty iterator. Each recipe appears at most once.
    /// Results follow catalog order. Lookup is case-sensitive and does not expand
    /// aliases, parent categories, or general substitution suggestions.
    pub fn recipes_by_ingredient<'a>(
        &'a self,
        ingredient_id: &str,
    ) -> impl Iterator<Item = &'a Recipe> + 'a {
        self.ingredient_index
            .get(ingredient_id)
            .into_iter()
            .flatten()
            .map(|&position| &self.recipes[position])
    }
}

/// Construct a semantic validation failure for any enclosing result type.
fn invalid<T>(message: String) -> Result<T, CatalogError> {
    Err(CatalogError::InvalidData(message))
}

/// Reject empty/ambiguous normalized ingredient names and blank relationship advice.
///
/// Repeating an alias for the same identity is harmless; mapping it to two IDs
/// would make lookups ambiguous. Products must remain separate from their categories.
fn validate_ingredient_names(ingredients: &[Ingredient]) -> Result<(), CatalogError> {
    let mut identities: HashMap<String, &str> = HashMap::new();

    for ingredient in ingredients {
        for text in std::iter::once(&ingredient.id)
            .chain(std::iter::once(&ingredient.name))
            .chain(&ingredient.aliases)
        {
            let key = crate::query::normalize(text).replace(' ', "");

            if key.is_empty() {
                return invalid(format!(
                    "ingredient {} has a blank name or alias",
                    ingredient.id
                ));
            }
            if let Some(previous) = identities.insert(key, &ingredient.id)
                && previous != ingredient.id
            {
                return invalid(format!(
                    "ambiguous ingredient name {text:?}: {previous} and {}",
                    ingredient.id
                ));
            }
        }
        if ingredient.substitutions.iter().any(|substitution| {
            substitution.notes.trim().is_empty() || substitution.ingredient == ingredient.id
        }) {
            return invalid(format!(
                "ingredient {} has an invalid substitution",
                ingredient.id
            ));
        }
        if ingredient
            .instructions
            .iter()
            .chain(&ingredient.notes)
            .any(|text| text.trim().is_empty())
        {
            return invalid(format!(
                "ingredient {} has blank instructions or notes",
                ingredient.id
            ));
        }
    }
    Ok(())
}

/// Reject IDs outside lowercase ASCII kebab-case and whitespace-only names.
pub(crate) fn validate_identity(id: &str, name: &str) -> Result<(), CatalogError> {
    if id.is_empty()
        || id.split('-').any(|part| {
            part.is_empty()
                || !part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
        || name.trim().is_empty()
    {
        return invalid(format!("invalid ID/name: {id:?}, {name:?}"));
    }
    Ok(())
}

/// Check positive decimal-string syntax without parsing through floating point.
///
/// Allows whole numbers and digits on both sides of a single decimal point.
/// Rejects zero, signs, fractions, exponents, whitespace, and non-ASCII digits.
pub(crate) fn valid_amount(amount: &str) -> bool {
    let mut parts = amount.split('.');
    let whole = parts.next().unwrap_or_default();
    let decimal = parts.next();

    !whole.is_empty()
        && whole.bytes().all(|b| b.is_ascii_digit())
        && decimal.is_none_or(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        && parts.next().is_none()
        && amount.bytes().any(|b| matches!(b, b'1'..=b'9'))
}

/// Whether a unit identifier is supported by the recipe format.
pub(crate) fn valid_unit(unit: &str) -> bool {
    matches!(unit, "fl_oz" | "dash" | "leaf" | "inch" | "piece" | "tsp")
}

/// Reject cycles in a graph whose parent IDs have already been validated.
///
/// Uses Kahn's algorithm to avoid recursive traversal of deep taxonomies.
fn validate_parent_graph(ingredients: &[Ingredient]) -> Result<(), CatalogError> {
    // Kahn's algorithm avoids recursion even for a deeply nested taxonomy.
    let mut remaining: HashMap<&str, usize> = ingredients
        .iter()
        .map(|i| (i.id.as_str(), i.parents.len()))
        .collect();
    let mut children: HashMap<&str, Vec<&str>> = HashMap::new();

    for ingredient in ingredients {
        for parent in &ingredient.parents {
            children.entry(parent).or_default().push(&ingredient.id);
        }
    }
    let mut ready: Vec<_> = remaining
        .iter()
        .filter_map(|(&id, &count)| (count == 0).then_some(id))
        .collect();
    let mut visited = 0;

    while let Some(id) = ready.pop() {
        visited += 1;

        for child in children.get(id).into_iter().flatten() {
            let count = remaining
                .get_mut(child)
                .expect("validated ingredient reference");
            *count -= 1;
            if *count == 0 {
                ready.push(child);
            }
        }
    }
    if visited != ingredients.len() {
        return invalid("ingredient parent relationships contain a cycle".into());
    }
    Ok(())
}

/// Deserialize sorted `.toml` entries and verify each ID against its file stem.
///
/// Filesystem and parse failures retain the relevant directory or file path.
fn load_directory<T: DeserializeOwned>(
    directory: &Path,
    id: impl Fn(&T) -> &str,
) -> Result<Vec<T>, CatalogError> {
    let read_error = |source| CatalogError::Read {
        path: directory.to_owned(),
        source,
    };
    let mut paths = fs::read_dir(directory)
        .map_err(read_error)?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(read_error)?;
    paths.retain(|path| {
        path.extension()
            .is_some_and(|extension| extension == "toml")
    });
    paths.sort();
    let mut values = Vec::with_capacity(paths.len());

    for path in paths {
        let text = fs::read_to_string(&path).map_err(|source| CatalogError::Read {
            path: path.clone(),
            source,
        })?;
        let value: T = toml::from_str(&text).map_err(|source| CatalogError::Parse {
            path: path.clone(),
            source,
        })?;
        if path.file_stem().and_then(|stem| stem.to_str()) != Some(id(&value)) {
            return invalid(format!(
                "{}: filename must match ID {:?}",
                path.display(),
                id(&value)
            ));
        }
        values.push(value);
    }
    Ok(values)
}
