//! Full-directory validation gathers independent failures instead of stopping early.

use std::{fs, path::Path};

use divebar::{Catalog, ValidationIssue, ValidationReport};
use tempfile::{TempDir, tempdir};

/// Create empty source directories for a fully isolated validation fixture.
fn fixture() -> TempDir {
    let root = tempdir().unwrap();

    fs::create_dir(root.path().join("ingredients")).unwrap();
    fs::create_dir(root.path().join("recipes")).unwrap();

    root
}

/// Run the aggregate validator against a fixture's two source directories.
fn validate(root: &Path) -> ValidationReport {
    Catalog::validate_directories(root.join("ingredients"), root.join("recipes"))
}

/// The real collection produces an empty error list and accurate file counts.
#[test]
fn valid_collection_has_no_errors() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let report = validate(&root);

    assert!(report.is_valid(), "{:?}", report.errors);
    assert_eq!(report.recipes, 200);
    assert_eq!(report.ingredients, 154);
    assert!(report.clone().errors.is_empty());
}

/// Bad syntax in either directory does not prevent semantic checks in other files.
#[test]
fn collects_parse_and_semantic_errors() {
    let root = fixture();

    fs::write(root.path().join("ingredients/broken.toml"), "broken = [").unwrap();
    fs::write(root.path().join("recipes/broken.toml"), "also = [").unwrap();
    fs::write(
        root.path().join("recipes/drink.toml"),
        r#"
id = "drink"
name = "Drink"
ingredients = [
  { ingredient = "missing-one", alternatives = ["missing-two"], amount = "1/2", unit = "bad" },
]
instructions = [""]
"#,
    )
    .unwrap();

    let report = validate(root.path());
    let messages = report
        .errors
        .iter()
        .map(|issue| issue.message.as_str())
        .collect::<Vec<_>>()
        .join("\n");

    assert!(!report.is_valid());
    assert_eq!(report.ingredients, 1);
    assert_eq!(report.recipes, 2);
    assert_eq!(report.errors.len(), 7);
    assert!(messages.contains("missing-one") && messages.contains("missing-two"));
    assert!(messages.contains("invalid decimal") && messages.contains("unknown unit"));
    assert!(messages.contains("instructions[1] is blank"));
    assert_eq!(
        report
            .errors
            .iter()
            .filter(|issue| issue.message.contains("parse TOML"))
            .count(),
        2
    );
}

/// Every invalid relationship, alias, advice field, identity, and filename is reported.
#[test]
fn collects_ingredient_errors() {
    let root = fixture();

    fs::write(
        root.path().join("ingredients/first.toml"),
        r#"
id = "first"
name = "First"
aliases = ["Shared", " "]
parents = ["missing-parent"]
notes = [" "]
instructions = [""]
substitutions = [
  { ingredient = "missing-target", notes = "" },
  { ingredient = "first", notes = "Self" },
]
"#,
    )
    .unwrap();
    fs::write(
        root.path().join("ingredients/wrong-file.toml"),
        r#"
id = "Second"
name = ""
aliases = ["shared"]
"#,
    )
    .unwrap();
    fs::write(
        root.path().join("ingredients/duplicate.toml"),
        "id = 'first'\nname = 'Duplicate'",
    )
    .unwrap();

    let report = validate(root.path());
    let messages = report
        .errors
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");

    for expected in [
        "blank ingredient name or alias",
        "ambiguous ingredient name",
        "missing-parent",
        "missing-target",
        "blank notes",
        "targets the ingredient itself",
        "notes[1] is blank",
        "instructions[1] is blank",
        "invalid ID/name",
        "filename must match",
        "duplicate ID",
    ] {
        assert!(
            messages.contains(expected),
            "missing {expected:?} in {messages}"
        );
    }
}

/// All cycle-affected ingredients are identified without blocking unrelated checks.
#[test]
fn collects_cycles_and_missing_parents() {
    let root = fixture();

    for (id, parent) in [
        ("first", "second"),
        ("second", "first"),
        ("child", "first"),
        ("other", "unknown"),
    ] {
        fs::write(
            root.path().join("ingredients").join(format!("{id}.toml")),
            format!("id = {id:?}\nname = {id:?}\nparents = [{parent:?}]"),
        )
        .unwrap();
    }

    let report = validate(root.path());

    assert_eq!(report.errors.len(), 4);
    assert_eq!(
        report
            .errors
            .iter()
            .filter(|issue| issue.message.contains("cyclic"))
            .count(),
        3
    );
    assert!(
        report
            .errors
            .iter()
            .any(|issue| issue.message.contains("unknown parent"))
    );
}

/// Recipe-level omissions are independent of duplicate IDs and filename mismatches.
#[test]
fn collects_incomplete_recipe_errors() {
    let root = fixture();

    for filename in ["first", "second"] {
        fs::write(
            root.path().join("recipes").join(format!("{filename}.toml")),
            r#"
id = "same"
name = ""
ingredients = []
instructions = []
"#,
        )
        .unwrap();
    }

    let report = validate(root.path());
    let text = report
        .errors
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");

    for expected in [
        "duplicate ID",
        "invalid ID/name",
        "filename must match",
        "one to six",
        "needs instructions",
    ] {
        assert!(text.contains(expected), "{text}");
    }
}

/// Both missing directories and unreadable TOML entries contribute diagnostics.
#[test]
fn collects_filesystem_errors_and_ignores_other_files() {
    let root = tempdir().unwrap();
    let report = validate(root.path());

    assert_eq!(report.errors.len(), 2);
    assert_eq!(report.ingredients, 0);
    assert_eq!(report.recipes, 0);

    let root = fixture();

    fs::create_dir(root.path().join("ingredients/not-a-file.toml")).unwrap();
    fs::write(root.path().join("ingredients/README.md"), "not TOML").unwrap();
    fs::write(root.path().join("recipes/bad.toml"), "invalid = [").unwrap();

    let report = validate(root.path());

    assert_eq!(report.errors.len(), 2);
    assert_eq!(report.ingredients, 1);
    assert_eq!(report.recipes, 1);
    assert!(
        report
            .errors
            .iter()
            .any(|issue| issue.message.contains("could not read file"))
    );
}

/// Output ordering is stable, and diagnostic/report types retain display/serialization.
#[test]
fn reports_are_stable_and_serializable() {
    let root = fixture();

    fs::write(root.path().join("recipes/z.toml"), "invalid = [").unwrap();
    fs::write(root.path().join("ingredients/a.toml"), "invalid = [").unwrap();

    let first = validate(root.path());
    let second = validate(root.path());

    assert_eq!(first.errors, second.errors);
    assert!(first.errors[0].path.ends_with("ingredients/a.toml"));
    assert!(
        toml::to_string(&first)
            .unwrap()
            .contains("could not parse TOML")
    );
    assert!(format!("{first:?}").contains("ValidationReport"));

    let mut report = ValidationReport::default();

    assert!(report.is_valid());

    report.errors.push(ValidationIssue {
        path: "bad.toml".into(),
        message: "problem".into(),
    });

    assert!(!report.is_valid());
    assert_eq!(report.errors[0].to_string(), "bad.toml: problem");
}
