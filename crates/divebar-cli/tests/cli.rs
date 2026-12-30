//! End-to-end command parsing, formats, searching, validation, and inventory behavior.

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

use serde_json::Value;
use tempfile::{TempDir, tempdir};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use unicode_width::UnicodeWidthStr;

/// Locate the real collection relative to the CLI workspace member.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Build an isolated CLI process, ignoring personal path, inventory, and color settings.
///
/// Most tests disable inventory explicitly through the environment. Inventory tests
/// set that variable to false before exercising automatic discovery or overrides.
fn command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_divebar"));
    command.current_dir(root());
    for key in [
        "DIVEBAR_INGREDIENTS_DIR",
        "DIVEBAR_RECIPES_DIR",
        "DIVEBAR_INVENTORY_FILE",
        "DIVEBAR_COLORSCHEME",
        "DIVEBAR_COLOR_DEPTH",
        "NO_COLOR",
        "CLICOLOR",
        "CLICOLOR_FORCE",
    ] {
        command.env_remove(key);
    }
    command.env("DIVEBAR_NO_INVENTORY", "true");
    command
}

/// Execute a successful command and decode its UTF-8 stdout.
fn success(args: &[&str]) -> String {
    let output = command().args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// Execute a command with JSON output and parse its result object.
fn json(args: &[&str]) -> Value {
    let mut all = vec!["--output", "json"];
    all.extend_from_slice(args);
    serde_json::from_str(&success(&all)).unwrap()
}

/// Assert an operational/usage failure has no partial success payload on stdout.
fn failure(output: Output, code: i32, message: &str) {
    assert_eq!(output.status.code(), Some(code));
    assert!(
        output.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(message),
        "{:?}",
        output.stderr
    );
}

/// Invalid validation runs return a complete report on stdout, not a load exception.
fn validation_failure(output: Output, message: &str) {
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty());

    let text = String::from_utf8(output.stdout).unwrap();

    assert!(
        text.contains("Catalog invalid") && text.contains(message),
        "{text}"
    );
}

/// Create a one-ingredient, one-recipe catalog for filesystem/validation fixtures.
fn fixture() -> TempDir {
    let directory = tempdir().unwrap();
    fs::create_dir(directory.path().join("ingredients")).unwrap();
    fs::create_dir(directory.path().join("recipes")).unwrap();
    fs::write(
        directory.path().join("ingredients/gin.toml"),
        "id = 'gin'\nname = 'Gin'",
    )
    .unwrap();
    fs::write(
        directory.path().join("recipes/test.toml"),
        r#"
id = "test"
name = "Test"
ingredients = [{ ingredient = "gin", amount = "2", unit = "fl_oz" }]
instructions = ["Stir."]
"#,
    )
    .unwrap();
    directory
}

/// Build a process running elsewhere while loading both real catalog directories.
fn elsewhere(directory: &Path) -> Command {
    let mut command = command();
    command
        .current_dir(directory)
        .arg("--ingredients-dir")
        .arg(root().join("ingredients"))
        .arg("--recipes-dir")
        .arg(root().join("recipes"));
    command
}

/// Parse a successful process result as JSON without losing stderr diagnostics.
fn output_json(output: Output) -> Value {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

/// The complete collection can be listed, and overview reports version/counts.
#[test]
fn lists_and_overview() {
    assert_eq!(
        json(&["ingredients", "list"])["ingredients"]
            .as_array()
            .unwrap()
            .len(),
        183
    );
    assert_eq!(
        json(&["recipes", "list"])["recipes"]
            .as_array()
            .unwrap()
            .len(),
        246
    );
    let overview = json(&["overview"]);
    assert_eq!(overview["application"], "divebar");
    assert_eq!(overview["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(overview["recipes"], 246);
    assert_eq!(overview["ingredients"], 183);
    assert!(overview.get("inventory_items").is_none());
}

/// Ingredient identity resolution and text search use library aliases and descriptions.
#[test]
fn ingredient_queries() {
    assert_eq!(
        json(&["ingredients", "show", "Kahlúa"])["ingredient"]["id"],
        "kahlua"
    );
    assert_eq!(
        json(&["ingredients", "show", "triplesec"])["ingredient"]["id"],
        "triple-sec"
    );
    let search = json(&["ingredients", "search", "coffee"]);
    assert!(
        search["ingredients"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["id"] == "kahlua")
    );
    assert_eq!(
        json(&["ingredients", "search", "coffee", "--limit", "1"])["ingredients"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(
        json(&["ingredients", "search", "xxxxxxxxxxxx"])["ingredients"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

/// Produce the documented case/accent-insensitive display-name ordering key.
fn ingredient_name_key(value: &Value) -> String {
    value["name"]
        .as_str()
        .unwrap()
        .to_lowercase()
        .nfkd()
        .filter(|character| !is_combining_mark(*character))
        .collect()
}

/// Ingredient lists support both alphabetical directions and most-used ordering.
#[test]
fn sorts_ingredients_by_name_or_usage() {
    let alpha = json(&["ingredients", "list"]);
    let reversed = json(&["ingredients", "list", "--sort", "reversed"]);
    let used = json(&["ingredients", "list", "--histogram", "--sort", "use"]);

    let alpha_items = alpha["ingredients"].as_array().unwrap();
    let reversed_items = reversed["ingredients"].as_array().unwrap();
    let used_items = used["ingredients"].as_array().unwrap();

    assert!(
        alpha_items
            .windows(2)
            .all(|pair| ingredient_name_key(&pair[0]) <= ingredient_name_key(&pair[1]))
    );
    assert_eq!(
        alpha_items
            .iter()
            .map(|item| &item["id"])
            .rev()
            .collect::<Vec<_>>(),
        reversed_items
            .iter()
            .map(|item| &item["id"])
            .collect::<Vec<_>>(),
    );
    assert!(used_items.windows(2).all(|pair| {
        let left = pair[0]["recipe_count"].as_u64().unwrap();
        let right = pair[1]["recipe_count"].as_u64().unwrap();

        left > right
            || (left == right && ingredient_name_key(&pair[0]) <= ingredient_name_key(&pair[1]))
    }));

    let hidden_counts = json(&["ingredients", "list", "--sort", "use"]);
    assert_eq!(
        hidden_counts["ingredients"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| &item["id"])
            .collect::<Vec<_>>(),
        used_items
            .iter()
            .map(|item| &item["id"])
            .collect::<Vec<_>>(),
    );
    assert!(
        alpha_items
            .iter()
            .all(|item| item.get("recipe_count").is_none())
    );
}

/// Histograms preserve flat ingredient records and accurate numeric counts in both formats.
#[test]
fn ingredient_histogram_machine_formats() {
    let value = json(&["ingredients", "list", "--histogram"]);
    let items = value["ingredients"].as_array().unwrap();
    let gin = items.iter().find(|item| item["id"] == "gin").unwrap();
    let unused = items.iter().find(|item| item["id"] == "bitters").unwrap();
    let drinks = json(&["ingredients", "recipes", "gin"]);

    assert_eq!(
        gin["recipe_count"].as_u64().unwrap() as usize,
        drinks["recipes"].as_array().unwrap().len()
    );
    assert_eq!(unused["recipe_count"], 0);
    assert!(gin.get("ingredient").is_none());

    let text = success(&[
        "-o",
        "toml",
        "ingredients",
        "list",
        "--histogram",
        "--sort",
        "use",
    ]);
    let parsed: toml::Value = toml::from_str(&text).unwrap();
    assert!(parsed["ingredients"][0]["recipe_count"].is_integer());
    assert!(parsed["ingredients"][0]["id"].is_str());
}

/// Plain histograms use ASCII, pretty cards use Unicode, and zero/empty results stay safe.
#[test]
fn ingredient_histogram_human_formats() {
    let plain = success(&[
        "--color",
        "always",
        "-o",
        "plain",
        "ingredients",
        "list",
        "--histogram",
        "--sort",
        "use",
    ]);
    let pretty = success(&["--color", "always", "ingredients", "list", "--histogram"]);

    assert!(plain.contains('#') && !plain.contains('█') && !plain.contains('\x1b'));
    assert!(pretty.contains('█') && pretty.contains('\x1b'));
    assert!(
        success(&[
            "-o",
            "plain",
            "ingredients",
            "search",
            "Kahlua",
            "--histogram"
        ])
        .contains("0 |")
    );
    assert!(
        success(&[
            "-o",
            "plain",
            "ingredients",
            "search",
            "xxxxxxxxxxxx",
            "--histogram"
        ])
        .contains("No ingredients found")
    );
}

/// Header separators, right-aligned counts, and bar origins stay in fixed display columns.
#[test]
fn ingredient_histogram_columns_are_aligned() {
    for format in ["plain", "pretty"] {
        let text = success(&[
            "--color",
            "never",
            "-o",
            format,
            "ingredients",
            "list",
            "--histogram",
            "--sort",
            "use",
        ]);

        let rows: Vec<_> = text.lines().filter(|line| line.contains(" | ")).collect();
        assert_eq!(rows.len(), 184, "{text}");

        let widths: Vec<_> = rows
            .iter()
            .map(|line| {
                let parts: Vec<_> = line.split('|').collect();
                assert_eq!(parts.len(), 3, "{line}");

                (
                    UnicodeWidthStr::width(parts[0]),
                    UnicodeWidthStr::width(parts[1]),
                )
            })
            .collect();

        assert!(widths.iter().all(|width| *width == widths[0]), "{text}");

        if format == "pretty" {
            assert!(
                text.lines().all(|line| UnicodeWidthStr::width(line) == 76),
                "{text}"
            );
        }
    }
}

/// Search sorting happens before limiting, and all sort values are discoverable in help.
#[test]
fn ingredient_search_sorting_and_help() {
    let all = json(&[
        "ingredients",
        "search",
        "liqueur",
        "--limit",
        "100",
        "--sort",
        "use",
        "--histogram",
    ]);
    let limited = json(&[
        "ingredients",
        "search",
        "liqueur",
        "--limit",
        "1",
        "--sort",
        "use",
        "--histogram",
    ]);

    assert_eq!(limited["ingredients"][0], all["ingredients"][0]);

    let help = success(&["--color", "never", "ingredients", "list", "--help"]);
    assert!(help.contains("--histogram") && help.contains("--sort"));

    for mode in ["alpha", "reversed", "use"] {
        assert!(help.contains(mode));
    }

    failure(
        command()
            .args(["ingredients", "list", "--sort", "invalid"])
            .output()
            .unwrap(),
        2,
        "invalid value",
    );
}

/// Inventory-filtered histograms count only makeable recipes, including zero-use categories.
#[test]
fn ingredient_histogram_respects_inventory() {
    let directory = tempdir().unwrap();
    fs::write(
        directory.path().join("Inventory.txt"),
        "gin\ncampari\nsweet-vermouth",
    )
    .unwrap();

    let value = output_json(
        elsewhere(directory.path())
            .env("DIVEBAR_NO_INVENTORY", "false")
            .args([
                "-o",
                "json",
                "ingredients",
                "list",
                "--histogram",
                "--sort",
                "use",
            ])
            .output()
            .unwrap(),
    );
    let items = value["ingredients"].as_array().unwrap();

    assert_eq!(items[0]["id"], "campari");
    assert_eq!(items[0]["recipe_count"], 2);
    assert_eq!(
        items.iter().find(|item| item["id"] == "gin").unwrap()["recipe_count"],
        1
    );
    assert!(items.iter().all(|item| item["id"] != "vodka"));
}

/// Recipe ingredient queries reuse exact indexes and optional subtype expansion.
#[test]
fn ingredient_recipe_queries() {
    let direct = json(&["ingredients", "recipes", "campari"]);
    let using = json(&["recipes", "using", "Campari"]);
    assert_eq!(direct["recipes"], using["recipes"]);
    assert!(
        direct["recipes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == "negroni")
    );
    let expanded = json(&["recipes", "using", "whiskey", "--include-subtypes"]);
    assert!(
        expanded["recipes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == "sin-cyn")
    );
    assert_eq!(
        json(&["ingredients", "drinks", "campari"])["recipes"],
        direct["recipes"]
    );
}

/// Fuzzy recipe search ranks transposed spellings, respects limits, and handles no matches.
#[test]
fn fuzzy_recipe_search() {
    assert_eq!(
        json(&["recipes", "search", "negrnoi"])["recipes"][0]["id"],
        "negroni"
    );
    assert_eq!(
        json(&["recipes", "search", "sour", "--limit", "2"])["recipes"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert!(
        json(&["recipes", "search", "zzzzzzzzzzzzzzzz"])["recipes"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

/// Detail and explicit similarity views include a Mezcal Negroni when examining Negroni.
#[test]
fn recipe_details_and_similarity() {
    let shown = json(&["recipes", "show", "Negroni"]);
    assert_eq!(shown["recipe"]["id"], "negroni");
    assert!(
        shown["similar"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["id"] == "mezcal-negroni")
    );
    assert!(
        !shown["recipe"]["instructions"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let similar = json(&["recipes", "similar", "negroni", "--limit", "2"]);
    assert_eq!(similar["similar"].as_array().unwrap().len(), 2);
    assert!(
        json(&["recipes", "show", "negroni", "--similar", "0"])["similar"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

/// Recommendations omit explanations/full recipes by default in machine formats.
#[test]
fn similar_drinks_are_compact_by_default() {
    for operation in ["show", "similar"] {
        let shown = json(&["recipes", operation, "negroni"]);
        for item in shown["similar"].as_array().unwrap() {
            assert_eq!(item.as_object().unwrap().len(), 3);
            assert!(item["id"].is_string());
            assert!(item["name"].is_string());
            assert!(item["score"].is_number());
            assert!(item.get("recipe").is_none());
            assert!(item.get("reasons").is_none());
        }
    }
}

/// Both human and machine formats honor the opt-in explanation flag.
#[test]
fn similar_details_are_opt_in_for_all_formats() {
    for operation in ["show", "similar"] {
        for format in ["plain", "pretty", "json", "toml"] {
            let base = [
                "--color", "never", "-o", format, "recipes", operation, "negroni",
            ];
            let compact = success(&base);
            let mut args = base.to_vec();
            args.push("--similar-show-details");
            let detailed = success(&args);
            assert!(!compact.contains("Shares "));
            assert!(detailed.contains("Shares "));
            if format == "json" {
                let value: Value = serde_json::from_str(&detailed).unwrap();
                assert!(
                    !value["similar"][0]["reasons"]
                        .as_array()
                        .unwrap()
                        .is_empty()
                );
                assert!(value["similar"][0].get("recipe").is_none());
            } else if format == "toml" {
                let value: toml::Value = toml::from_str(&detailed).unwrap();
                assert!(
                    !value["similar"][0]["reasons"]
                        .as_array()
                        .unwrap()
                        .is_empty()
                );
                assert!(value["similar"][0].get("recipe").is_none());
            }
        }
    }
}

/// The explicit disable flag works in every format and overrides count/detail options.
#[test]
fn recipe_show_can_disable_similar_drinks() {
    for format in ["plain", "pretty", "json", "toml"] {
        let text = success(&[
            "--color",
            "never",
            "-o",
            format,
            "recipes",
            "show",
            "negroni",
            "--similar",
            "10",
            "--similar-show-details",
            "--no-similar",
        ]);
        assert!(text.contains("Negroni"));
        assert!(!text.contains("Boulevardier") && !text.contains("Shares "));
        if format == "json" {
            let value: Value = serde_json::from_str(&text).unwrap();
            assert!(value["similar"].as_array().unwrap().is_empty());
        } else if format == "toml" {
            let value: toml::Value = toml::from_str(&text).unwrap();
            assert!(value["similar"].as_array().unwrap().is_empty());
        } else {
            assert!(!text.contains("Similar drinks"));
            assert!(text.contains("Instructions"));
        }
    }
    let help = success(&["--color", "never", "recipes", "show", "--help"]);
    assert!(help.contains("--no-similar") && help.contains("--similar-show-details"));
}

/// All response shapes produce valid TOML and JSON, including nested recipe arrays.
#[test]
fn structured_formats_round_trip() {
    let operations: &[&[&str]] = &[
        &["ingredients", "list"],
        &["ingredients", "show", "simple-syrup"],
        &["recipes", "list"],
        &["recipes", "show", "negroni"],
        &["recipes", "similar", "negroni"],
        &["validate"],
        &["overview"],
        &["recipes", "search", "zzzzzzzzzzzzzzzz"],
    ];
    for operation in operations {
        for format in ["toml", "json"] {
            let mut args = vec!["--color", "always", "--output", format];
            args.extend_from_slice(operation);
            let text = success(&args);
            assert!(!text.contains('\x1b'));
            if format == "json" {
                let value: Value = serde_json::from_str(&text).unwrap();
                assert!(value["kind"].is_string());
            } else {
                let value: toml::Value = toml::from_str(&text).unwrap();
                assert!(value["kind"].is_str());
            }
        }
    }
}

/// Plain output is unstyled and complete, while pretty output honors color policy.
#[test]
fn terminal_formats_and_color() {
    let plain = success(&[
        "--color", "always", "-o", "plain", "recipes", "show", "negroni",
    ]);
    assert!(!plain.contains('\x1b') && !plain.contains('╭'));
    for text in [
        "Ingredients",
        "Instructions",
        "1 oz Campari",
        "Mezcal Negroni",
    ] {
        assert!(plain.contains(text), "{text}");
    }
    let pretty = success(&["--color", "always", "recipes", "show", "negroni"]);
    assert!(pretty.contains('\x1b') && pretty.contains("DIVEBAR") && pretty.contains('╭'));
    let never = success(&["--color", "never", "recipes", "show", "negroni"]);
    assert!(!never.contains('\x1b'));
    assert!(never.lines().all(|line| UnicodeWidthStr::width(line) == 76));
    let auto = success(&["overview"]);
    assert!(
        !auto.contains('\x1b'),
        "redirected auto output should be unstyled"
    );
    let no_color = command()
        .env("NO_COLOR", "1")
        .args(["overview"])
        .output()
        .unwrap();
    assert!(!String::from_utf8(no_color.stdout).unwrap().contains('\x1b'));
}

/// Ingredient detail output includes syrup instructions, aliases, and substitution advice.
#[test]
fn ingredient_details_are_complete() {
    let text = success(&["-o", "plain", "ingredients", "show", "simple-syrup"]);
    for expected in [
        "Simple syrup",
        "Aliases",
        "Instructions",
        "Refrigerate",
        "Honey syrup",
    ] {
        assert!(
            text.to_lowercase().contains(&expected.to_lowercase()),
            "{text}"
        );
    }
}

/// Colored help is available without loading data, and explicit no-color is respected.
#[test]
fn help_version_and_usage() {
    let directory = tempdir().unwrap();
    let colored = command()
        .current_dir(directory.path())
        .args(["--color=always", "--help"])
        .output()
        .unwrap();
    assert!(colored.status.success());
    let text = String::from_utf8(colored.stdout).unwrap();
    assert!(text.contains('\x1b'));
    for command in ["ingredients", "recipes", "validate", "overview"] {
        assert!(text.contains(command));
    }
    let plain = success(&["--color", "never", "recipes", "--help"]);
    assert!(!plain.contains('\x1b') && plain.contains("similar"));
    assert!(success(&["--version"]).contains("divebar"));
    failure(
        command().output().unwrap(),
        1,
        "interactive mode requires terminal",
    );
    failure(
        command()
            .args(["recipes", "search", "gin", "--limit", "0"])
            .output()
            .unwrap(),
        2,
        "invalid value",
    );
    failure(
        command()
            .args(["--output", "xml", "overview"])
            .output()
            .unwrap(),
        2,
        "invalid value",
    );
    failure(
        command().args(["nonsense"]).output().unwrap(),
        2,
        "unrecognized subcommand",
    );
}

/// Unknown records and missing directories exit with errors rather than empty success.
#[test]
fn operational_errors() {
    failure(
        command()
            .args(["recipes", "show", "not-a-drink"])
            .output()
            .unwrap(),
        1,
        "unknown recipe",
    );
    failure(
        command()
            .args(["ingredients", "show", "not-an-ingredient"])
            .output()
            .unwrap(),
        1,
        "unknown ingredient",
    );
    failure(
        command()
            .args(["recipes", "using", "not-an-ingredient"])
            .output()
            .unwrap(),
        1,
        "unknown ingredient",
    );
    let directory = tempdir().unwrap();
    failure(
        command()
            .current_dir(directory.path())
            .args(["overview"])
            .output()
            .unwrap(),
        1,
        "ingredients",
    );
}

/// Relative default data paths work from a new working directory without compilation paths.
#[test]
fn defaults_are_current_directory_relative() {
    let directory = fixture();
    let value = output_json(
        command()
            .current_dir(directory.path())
            .args(["-o", "json", "overview"])
            .output()
            .unwrap(),
    );
    assert_eq!(value["recipes"], 1);
    assert_eq!(value["ingredients"], 1);
}

/// Environment paths can be configured separately; explicit flags take precedence.
#[test]
fn path_environment_and_flag_overrides() {
    let directory = fixture();
    let value = output_json(
        command()
            .current_dir(directory.path())
            .env("DIVEBAR_INGREDIENTS_DIR", root().join("ingredients"))
            .env("DIVEBAR_RECIPES_DIR", root().join("recipes"))
            .args(["-o", "json", "overview"])
            .output()
            .unwrap(),
    );
    assert_eq!(value["recipes"], 246);
    let value = output_json(
        command()
            .current_dir(directory.path())
            .env("DIVEBAR_INGREDIENTS_DIR", "/nonexistent/ingredients")
            .env("DIVEBAR_RECIPES_DIR", "/nonexistent/recipes")
            .args([
                "-o",
                "json",
                "overview",
                "--ingredients-dir",
                "ingredients",
                "--recipes-dir",
                "recipes",
            ])
            .output()
            .unwrap(),
    );
    assert_eq!(value["recipes"], 1);
}

/// Validation reads the complete catalog and detects missing ingredient definitions.
#[test]
fn validates_cross_file_references() {
    let report = json(&["validate"]);
    assert_eq!(report["valid"], true);
    assert_eq!(report["recipes"], 246);
    let directory = fixture();
    fs::remove_file(directory.path().join("ingredients/gin.toml")).unwrap();
    validation_failure(
        command()
            .current_dir(directory.path())
            .args(["-o", "plain", "validate"])
            .output()
            .unwrap(),
        "unknown ingredient gin",
    );
}

/// Malformed TOML and semantically invalid decimals are rejected by the validator.
#[test]
fn rejects_malformed_and_invalid_data() {
    let directory = fixture();
    let file = directory.path().join("recipes/test.toml");
    let original = fs::read_to_string(&file).unwrap();
    fs::write(
        &file,
        original.replace("amount = \"2\"", "amount = \"1/2\""),
    )
    .unwrap();
    validation_failure(
        command()
            .current_dir(directory.path())
            .args(["-o", "plain", "validate"])
            .output()
            .unwrap(),
        "invalid decimal",
    );
    fs::write(&file, "not = [valid").unwrap();
    validation_failure(
        command()
            .current_dir(directory.path())
            .args(["-o", "plain", "validate"])
            .output()
            .unwrap(),
        "test.toml",
    );
}

/// Invalid catalogs yield all diagnostics in every format and still exit nonzero.
#[test]
fn validator_reports_all_errors_in_one_pass() {
    let directory = fixture();

    fs::remove_file(directory.path().join("ingredients/gin.toml")).unwrap();
    fs::write(
        directory.path().join("ingredients/broken.toml"),
        "invalid = [",
    )
    .unwrap();
    fs::write(directory.path().join("recipes/test.toml"), r#"
id = "test"
name = "Test"
ingredients = [
  { ingredient = "gin", alternatives = ["missing-two", "missing-three"], amount = "1/2", unit = "bad" },
]
instructions = [""]
"#).unwrap();

    for format in ["plain", "pretty", "json", "toml"] {
        let output = command()
            .current_dir(directory.path())
            .args(["--color", "never", "-o", format, "validate"])
            .output()
            .unwrap();

        assert_eq!(output.status.code(), Some(1));
        assert!(output.stderr.is_empty());

        let text = String::from_utf8(output.stdout).unwrap();

        if format == "json" {
            let value: Value = serde_json::from_str(&text).unwrap();

            assert_eq!(value["valid"], false);
            assert_eq!(value["ingredients"], 1);
            assert_eq!(value["recipes"], 1);
            assert_eq!(value["errors"].as_array().unwrap().len(), 7);
            assert!(
                value["errors"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|issue| { issue["path"].is_string() && issue["message"].is_string() })
            );
        } else if format == "toml" {
            let value: toml::Value = toml::from_str(&text).unwrap();

            assert_eq!(value["valid"].as_bool(), Some(false));
            assert_eq!(value["errors"].as_array().unwrap().len(), 7);
        } else {
            assert!(
                text.contains("Catalog invalid") && text.contains("Errors (7)"),
                "{text}"
            );
        }
    }
}

/// Validation reports both missing directories instead of aborting on the first.
#[test]
fn validator_reports_all_missing_directories() {
    let directory = tempdir().unwrap();
    let output = command()
        .current_dir(directory.path())
        .args(["-o", "json", "validate"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1));

    let value: Value = serde_json::from_slice(&output.stdout).unwrap();

    assert_eq!(value["errors"].as_array().unwrap().len(), 2);
    assert!(
        value["errors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["path"] == "ingredients")
    );
    assert!(
        value["errors"]
            .as_array()
            .unwrap()
            .iter()
            .any(|issue| issue["path"] == "recipes")
    );
}

/// Default inventory discovery is based on cwd, independent of configured data paths.
#[test]
fn inventory_defaults_to_current_directory() {
    let directory = tempdir().unwrap();
    fs::write(
        directory.path().join("Inventory.txt"),
        "gin\ncampari\nsweet-vermouth",
    )
    .unwrap();
    let listed = output_json(
        elsewhere(directory.path())
            .env("DIVEBAR_NO_INVENTORY", "false")
            .args(["-o", "json", "recipes", "list"])
            .output()
            .unwrap(),
    );
    assert_eq!(listed["recipes"].as_array().unwrap().len(), 2);
    assert!(
        listed["recipes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|recipe| recipe["id"] == "negroni")
    );
    let shown = output_json(
        elsewhere(directory.path())
            .env("DIVEBAR_NO_INVENTORY", "false")
            .args(["-o", "json", "recipes", "show", "boulevardier"])
            .output()
            .unwrap(),
    );
    assert_eq!(shown["available"], false);
}

/// Missing default inventory files disable filtering rather than failing the command.
#[test]
fn missing_default_inventory_is_optional() {
    let directory = tempdir().unwrap();
    let value = output_json(
        elsewhere(directory.path())
            .env("DIVEBAR_NO_INVENTORY", "false")
            .args(["-o", "json", "recipes", "list"])
            .output()
            .unwrap(),
    );
    assert_eq!(value["recipes"].as_array().unwrap().len(), 246);
}

/// Environment inventory paths, CLI overrides, and disable precedence are independent.
#[test]
fn inventory_overrides_and_disable() {
    let directory = tempdir().unwrap();
    fs::write(
        directory.path().join("first.txt"),
        "gin\ncampari\nsweet-vermouth",
    )
    .unwrap();
    fs::write(directory.path().join("second.txt"), "").unwrap();
    let value = output_json(
        elsewhere(directory.path())
            .env("DIVEBAR_NO_INVENTORY", "false")
            .env("DIVEBAR_INVENTORY_FILE", "first.txt")
            .args(["-o", "json", "recipes", "list"])
            .output()
            .unwrap(),
    );
    assert_eq!(value["recipes"].as_array().unwrap().len(), 2);
    let value = output_json(
        elsewhere(directory.path())
            .env("DIVEBAR_NO_INVENTORY", "false")
            .env("DIVEBAR_INVENTORY_FILE", "first.txt")
            .args([
                "--inventory-file",
                "second.txt",
                "-o",
                "json",
                "recipes",
                "list",
            ])
            .output()
            .unwrap(),
    );
    assert!(value["recipes"].as_array().unwrap().is_empty());
    for disable_with_flag in [true, false] {
        let mut cmd = elsewhere(directory.path());
        cmd.env("DIVEBAR_INVENTORY_FILE", "missing.txt");
        if disable_with_flag {
            cmd.env("DIVEBAR_NO_INVENTORY", "false")
                .arg("--no-inventory");
        }
        let value = output_json(
            cmd.args(["-o", "json", "recipes", "list"])
                .output()
                .unwrap(),
        );
        assert_eq!(value["recipes"].as_array().unwrap().len(), 246);
    }
}

/// Empty inventories filter all lists while stats and explicit details remain useful.
#[test]
fn inventory_applies_to_lists_searches_and_recommendations() {
    let directory = tempdir().unwrap();
    fs::write(directory.path().join("Inventory.txt"), "").unwrap();
    let operations: &[(&[&str], &str)] = &[
        (&["recipes", "list"], "recipes"),
        (&["recipes", "search", "negroni"], "recipes"),
        (&["recipes", "using", "gin"], "recipes"),
        (&["ingredients", "recipes", "gin"], "recipes"),
        (&["ingredients", "list"], "ingredients"),
        (&["ingredients", "search", "gin"], "ingredients"),
        (&["recipes", "similar", "negroni"], "similar"),
    ];
    for (operation, key) in operations {
        let value = output_json(
            elsewhere(directory.path())
                .env("DIVEBAR_NO_INVENTORY", "false")
                .args(["-o", "json"])
                .args(*operation)
                .output()
                .unwrap(),
        );
        assert!(value[key].as_array().unwrap().is_empty(), "{operation:?}");
    }
    let overview = output_json(
        elsewhere(directory.path())
            .env("DIVEBAR_NO_INVENTORY", "false")
            .args(["-o", "json", "overview"])
            .output()
            .unwrap(),
    );
    assert_eq!(overview["available_recipes"], 0);
    assert_eq!(overview["inventory_items"], 0);
    assert_eq!(overview["recipes"], 246);
}

/// Availability filtering happens before result limits so lower-ranked viable matches survive.
#[test]
fn filters_before_applying_search_limits() {
    let directory = tempdir().unwrap();
    fs::write(
        directory.path().join("Inventory.txt"),
        "jamaican-rum\ncampari\nsweet-vermouth",
    )
    .unwrap();
    let value = output_json(
        elsewhere(directory.path())
            .env("DIVEBAR_NO_INVENTORY", "false")
            .args(["-o", "json", "recipes", "search", "negroni", "--limit", "1"])
            .output()
            .unwrap(),
    );
    assert_eq!(value["recipes"][0]["id"], "kingston-negroni");
}

/// Explicit missing/invalid inventory files fail, but validation deliberately ignores them.
#[test]
fn inventory_errors_and_validator_independence() {
    let directory = tempdir().unwrap();
    let mut cmd = elsewhere(directory.path());
    cmd.env("DIVEBAR_NO_INVENTORY", "false");
    failure(
        cmd.args(["--inventory-file", "missing.txt", "overview"])
            .output()
            .unwrap(),
        1,
        "missing.txt",
    );
    fs::write(directory.path().join("Inventory.txt"), "not-real").unwrap();
    failure(
        elsewhere(directory.path())
            .env("DIVEBAR_NO_INVENTORY", "false")
            .args(["overview"])
            .output()
            .unwrap(),
        1,
        "inventory line 1",
    );
    let validated = output_json(
        elsewhere(directory.path())
            .env("DIVEBAR_NO_INVENTORY", "false")
            .args(["--inventory-file", "missing.txt", "-o", "json", "validate"])
            .output()
            .unwrap(),
    );
    assert_eq!(validated["valid"], true);
}

/// Closing a pipe early is a normal shell interaction, not an application failure.
#[test]
fn tolerates_closed_stdout_pipe() {
    let mut child = command()
        .args(["-o", "json", "recipes", "list"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
}
