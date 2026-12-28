//! Unit-label display tests independent of the stored machine representation.

use super::{histogram_width, unit_label};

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
        ("tsp", "2", "tsp"),
        ("future-unit", "1", "future-unit"),
    ] {
        assert_eq!(unit_label(unit, amount), expected);
    }
}

/// Empty and zero-count histograms are safe, while nonzero counts remain visible.
#[test]
fn histogram_bar_scaling() {
    assert_eq!(histogram_width(0, 0, 24), 0);
    assert_eq!(histogram_width(0, 10, 24), 0);
    assert_eq!(histogram_width(1, 100, 24), 1);
    assert_eq!(histogram_width(5, 10, 24), 12);
    assert_eq!(histogram_width(10, 10, 24), 24);
    assert_eq!(histogram_width(20, 10, 24), 24);
    assert_eq!(histogram_width(5, 10, 8), 4);
    assert_eq!(histogram_width(10, 10, 0), 0);
    assert_eq!(histogram_width(usize::MAX, usize::MAX, 24), 24);
}
