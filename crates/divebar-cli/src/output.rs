//! Render the same command response as styled text, plain text, TOML, or JSON.

use divebar::Catalog;

use crate::Result;
use format::OutputFormat;
use response::Response;

/// User-selectable output formats.
pub(crate) mod format;

/// Serializable built-in colorscheme summaries.
pub(crate) mod colorscheme_listing;

/// Ingredient listing records with optional recipe-use counts.
pub(crate) mod ingredient_listing;

/// Complete, unstyled human-readable record rendering.
mod plain;

/// Terminal-friendly box drawing and ANSI styling.
mod pretty;

/// Serializable command-result envelope.
pub(crate) mod response;

/// Compact similar-drink identities and optionally requested explanations.
pub(crate) mod similar_drink;

/// Render a response without writing to a stream.
///
/// Only pretty output can contain ANSI escapes. Serialization failures propagate
/// to the executable's stderr/error handling instead of contaminating stdout.
pub(crate) fn render(
    response: &Response<'_>,
    catalog: &Catalog,
    format: OutputFormat,
    theme: &divebar_tui::Theme,
) -> Result<String> {
    Ok(match format {
        OutputFormat::Pretty => pretty::render(&plain::render(response, catalog, true), theme),
        OutputFormat::Plain => plain::render(response, catalog, false),
        OutputFormat::Toml => toml::to_string_pretty(response)?,
        OutputFormat::Json => serde_json::to_string_pretty(response)?,
    })
}
