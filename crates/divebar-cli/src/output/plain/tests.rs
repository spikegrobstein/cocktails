//! Unit-label display tests independent of the stored machine representation.

use super::unit_label;

/// Human-readable labels cover singulars, plurals, lengths, and storage fallbacks.
#[test]
fn readable_unit_labels() {
    for (unit, amount, expected) in [
        ("fl_oz", "0.75", "oz"),
        ("dash", "1", "dash"),
        ("dash", "2", "dashes"),
        ("leaf", "1", "leaf"),
        ("leaf", "8", "leaves"),
        ("inch", "2", "in"),
        ("piece", "1", "piece"),
        ("piece", "2", "pieces"),
        ("future-unit", "1", "future-unit"),
    ] {
        assert_eq!(unit_label(unit, amount), expected);
    }
}
