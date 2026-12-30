//! Whole-catalog validation reporting, including all independently detected errors.

use std::path::Path;

use divebar::Catalog;

use crate::output::response::Response;

/// Validate every file without inventory filtering or a fail-fast catalog load.
pub(crate) fn run(ingredients: &Path, recipes: &Path) -> Response<'static> {
    let report = Catalog::validate_directories(ingredients, recipes);

    Response::Validation {
        valid: report.is_valid(),
        recipes: report.recipes,
        ingredients: report.ingredients,
        errors: report.errors,
    }
}
