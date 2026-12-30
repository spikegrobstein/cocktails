//! Context-specific list ordering.

/// Primary sort choice; reversal is tracked independently.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SortOrder {
    /// Case/accent-insensitive display-name ordering.
    #[default]
    Name,

    /// Most recipe uses for ingredients, or most required ingredients for recipes.
    Count,
}

impl SortOrder {
    /// Cycle between alphabetical and contextual count ordering.
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Name => Self::Count,
            Self::Count => Self::Name,
        }
    }
}
