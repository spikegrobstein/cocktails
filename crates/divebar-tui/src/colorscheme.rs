//! Built-in palettes and strictly validated local TOML colorscheme plugins.

use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::colorscheme_definition::ColorschemeDefinition;
use crate::{ColorschemeError, Palette};

/// A complete, immutable, versioned colorscheme loaded without executing plugin code.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "ColorschemeDefinition", into = "ColorschemeDefinition")]
pub struct Colorscheme {
    /// Explicit schema version; currently only version one is supported.
    version: u32,

    /// Human-readable, single-line display name.
    name: String,

    /// Semantic palette independent of terminal color depth.
    colors: Palette,
}

impl Colorscheme {
    /// Registered built-in selection names in alphabetical order.
    ///
    /// Explicit file plugins are not scanned or installed into a global registry.
    pub fn builtin_names() -> &'static [&'static str] {
        &["catppuccin", "tokyonight"]
    }

    /// Tokyo Night's dark Night palette, the default built-in scheme.
    pub fn tokyonight() -> Self {
        Self::from_toml(include_str!("../colorschemes/tokyonight.toml"))
            .expect("validated built-in Tokyo Night colorscheme")
    }

    /// Catppuccin's dark Mocha palette.
    pub fn catppuccin() -> Self {
        Self::from_toml(include_str!("../colorschemes/catppuccin.toml"))
            .expect("validated built-in Catppuccin colorscheme")
    }

    /// Load a built-in name (`tokyonight` or `catppuccin`) or an explicit local file.
    ///
    /// Relative files resolve from the process's current directory. Built-in names
    /// are reserved; prefix a same-named file with `./` to load it instead.
    ///
    /// # Errors
    ///
    /// Returns read/parse/validation errors without falling back to a different scheme.
    pub fn load(choice: impl AsRef<Path>) -> Result<Self, ColorschemeError> {
        let choice = choice.as_ref();
        match choice.to_str() {
            Some("tokyonight") => Ok(Self::tokyonight()),
            Some("catppuccin") => Ok(Self::catppuccin()),
            _ => {
                let text = fs::read_to_string(choice).map_err(|source| ColorschemeError::Read {
                    path: choice.to_owned(),
                    source,
                })?;
                Self::from_toml(&text)
            }
        }
    }

    /// Parse a complete version-one TOML colorscheme with strict role names and hex colors.
    ///
    /// # Errors
    ///
    /// Rejects malformed TOML, missing/unknown fields, invalid colors, unsupported
    /// versions, and blank/control-containing display names.
    pub fn from_toml(text: &str) -> Result<Self, ColorschemeError> {
        let definition: ColorschemeDefinition = toml::from_str(text)?;
        definition.try_into()
    }

    /// User-facing scheme name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Borrow semantic colors without permitting mutation of a validated scheme.
    pub fn colors(&self) -> &Palette {
        &self.colors
    }
}

impl TryFrom<ColorschemeDefinition> for Colorscheme {
    type Error = ColorschemeError;

    /// Validate metadata after strict structural and RGB decoding.
    fn try_from(definition: ColorschemeDefinition) -> Result<Self, Self::Error> {
        if definition.version != 1 {
            return Err(ColorschemeError::Version(definition.version));
        }
        if definition.name.trim().is_empty() || definition.name.chars().any(char::is_control) {
            return Err(ColorschemeError::Name);
        }
        Ok(Self {
            version: definition.version,
            name: definition.name,
            colors: definition.colors,
        })
    }
}

impl From<Colorscheme> for ColorschemeDefinition {
    /// Preserve all semantic roles and the schema version when serializing.
    fn from(scheme: Colorscheme) -> Self {
        Self {
            version: scheme.version,
            name: scheme.name,
            colors: scheme.colors,
        }
    }
}
