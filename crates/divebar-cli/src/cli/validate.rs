//! Success reporting for a catalog that has passed the library's full validation.

use divebar::Catalog;

use crate::output::response::Response;

/// Report validated record counts; load/validation failures exit before dispatch.
pub(crate) fn run(catalog: &Catalog) -> Response<'_> {
    Response::Validation {
        valid: true,
        recipes: catalog.recipes().len(),
        ingredients: catalog.ingredients().len(),
    }
}
