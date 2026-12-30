//! Typed destinations keep catalog identities separate from external URLs.

/// Destination of a selectable detail link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTarget {
    /// A canonical ingredient ID, not a substitution or inferred equivalent.
    Ingredient(String),

    /// A canonical recipe ID.
    Recipe(String),

    /// An absolute HTTP(S) URL; other schemes are never offered to the browser.
    Url(String),
}

/// Accept only absolute web URLs without embedded credentials or control characters.
pub(crate) fn web_url(text: &str) -> Option<String> {
    if text.chars().any(char::is_control) {
        return None;
    }

    let parsed = url::Url::parse(text).ok()?;
    (matches!(parsed.scheme(), "http" | "https")
        && parsed.host_str().is_some()
        && parsed.username().is_empty()
        && parsed.password().is_none())
    .then(|| text.to_owned())
}

#[cfg(test)]
mod tests {
    //! Source references must not launch arbitrary URI schemes.

    use super::*;

    /// Only well-formed absolute web addresses are offered as external links.
    #[test]
    fn web_url_validation() {
        for source in [
            "https://example.com/a?q=1#b",
            "http://example.com",
            "https://例え.jp/",
        ] {
            assert_eq!(web_url(source).as_deref(), Some(source));
        }
        for source in [
            "Book, page 30",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "mailto:hi@example.com",
            "https://",
            "https://user:pass@example.com",
            "https://example.com/\n",
            "/relative",
            "https://example.com/\x1b",
        ] {
            assert!(web_url(source).is_none(), "{source:?}");
        }
    }
}
