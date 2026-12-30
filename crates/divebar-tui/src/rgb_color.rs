//! Strict hexadecimal RGB colors for portable, data-only colorschemes.

use serde::{Deserialize, Serialize};

/// An sRGB color serialized as a quoted `#RRGGBB` string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct RgbColor {
    /// Red channel, from 0 through 255.
    pub red: u8,

    /// Green channel, from 0 through 255.
    pub green: u8,

    /// Blue channel, from 0 through 255.
    pub blue: u8,
}

impl TryFrom<String> for RgbColor {
    type Error = String;

    /// Parse exactly six hexadecimal digits after `#`, accepting either letter case.
    ///
    /// # Errors
    ///
    /// Rejects named colors, short hex, alpha channels, whitespace, and non-ASCII digits.
    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.len() != 7
            || !value.starts_with('#')
            || !value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
        {
            return Err(format!("expected a color in #RRGGBB format, got {value:?}"));
        }

        let channel = |start| {
            u8::from_str_radix(&value[start..start + 2], 16).expect("validated hexadecimal channel")
        };
        Ok(Self {
            red: channel(1),
            green: channel(3),
            blue: channel(5),
        })
    }
}

impl From<RgbColor> for String {
    /// Serialize RGB in canonical lowercase hexadecimal.
    fn from(color: RgbColor) -> Self {
        format!("#{:02x}{:02x}{:02x}", color.red, color.green, color.blue)
    }
}
