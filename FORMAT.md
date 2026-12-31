# Recipe format

Each file in `recipes/` is one recipe for **one drink**, stored as UTF-8 TOML. There is no servings field; all quantities follow this convention. These files are the source of truth: edit them directly and browse them on GitHub. No database or application is needed to read the collection.

```toml
id = "negroni"
name = "Negroni"
description = "Bittersweet, herbal, and spirit-forward."
ingredients = [
  { ingredient = "gin", amount = "1", unit = "fl_oz" },
  { ingredient = "campari", amount = "1", unit = "fl_oz" },
  { ingredient = "sweet-vermouth", amount = "1", unit = "fl_oz" },
]
instructions = [
  "Stir everything with ice until well chilled.",
  "Strain into a rocks glass over fresh ice.",
]
```

## Recipe fields

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | String | Stable, lowercase kebab-case identifier; matches the filename without `.toml` |
| `name` | String | Human-readable recipe name |
| `description` | Optional string | Short description |
| `sources` | Optional array of strings | Source URLs preserved from the original notes |
| `notes` | Optional array of strings | Variations, substitutions, and other advice |
| `ingredients` | Array of records | Ordered ingredient requirements |
| `instructions` | Array of strings | Ordered preparation steps |

Omit optional fields when there is nothing to record. All fields belong to the recipe; inline ingredient records avoid accidentally putting instructions or notes inside an ingredient table.

## Ingredient records

| Field | Type | Meaning |
| --- | --- | --- |
| `ingredient` | String | Consistent kebab-case ingredient identifier |
| `amount` | String | Positive base-10 whole number or decimal: `"2"`, `"1.5"`, `"0.75"`; no fractions |
| `unit` | String | Unit identifier from the table below |
| `preparation` | Optional string | Size or preparation detail, such as `"large"` or `"cooled briefly"` |
| `alternatives` | Optional array of strings | Explicit recipe-approved alternatives to this ingredient |

Store amounts in decimal notation, not fractions: use `"0.75"` rather than `"3/4"`. Whole amounts can stay as `"2"` rather than `"2.0"`. Amounts remain strings so a loader can parse them exactly without binary floating-point rounding. A display layer may render decimals as fractions when useful; that is a presentation choice, not the storage format. Amount and unit are separate from ingredient identity for querying and scaling.

| Unit | Meaning |
| --- | --- |
| `fl_oz` | US fluid ounce (volume, not weight) |
| `dash` | Dash; do not assume a universal volume |
| `leaf` | Leaf count |
| `inch` | Length of an ingredient, such as cucumber |
| `piece` | One whole item, such as an egg, or the white from one egg as specified by the ingredient |
| `tsp` | Level teaspoon of a liquid, syrup, preserve, or dry ingredient |

An ingredient with `alternatives = ["rye"]` requires either its primary ingredient or rye, not both. These are choices stated in this particular recipe, not global ingredient equivalences. Advice such as omitting syrup remains in notes.

Use specific product identifiers where the recipe specifies them: `cointreau`, `licor-43`, `skrewball`, and `cynar-70`. Each ingredient reference, including recipe alternatives, must match an ingredient file in `ingredients/`.

Glass types, tags, roles, and other query metadata can be added during data-model work. They have deliberately not been guessed during this conversion, especially where the original instructions only say “glass.”

There is one TOML file per existing recipe and no separately maintained Markdown copy of recipe specifications. [DRINKS.md](DRINKS.md) provides the browsable drink and ingredient indexes; the root README links to it.

## Ingredient catalog

Each file in `ingredients/` describes one ingredient, product, or category. Its filename matches its stable `id`. Recipes use that ID; interfaces use its `name` for display.

```toml
id = "cointreau"
name = "Cointreau"
parents = ["triple-sec"]
description = "A branded triple sec orange liqueur."
substitutions = [
  { ingredient = "triple-sec", notes = "Check sweetness and alcohol strength when using another triple sec." },
]
```

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | String | Stable kebab-case identifier matching the filename |
| `name` | String | Display name, preserving capitalization and accents |
| `aliases` | Optional array of strings | Alternate spellings, names, and curated common typos for this identity |
| `parents` | Optional array of ingredient IDs | Broader categories this ingredient belongs to |
| `description` | Optional string | Short explanation |
| `notes` | Optional array of strings | Usage advice and cautions |
| `substitutions` | Optional array of records | Directed, contextual alternatives; each record has `ingredient` and `notes` |
| `instructions` | Optional array of strings | Ordered steps for preparing the ingredient itself |
| `inventory_group` | Optional `"booze"` or `"extra"` | Curated inventory-browser grouping; defaults to `"extra"` and is not inferred from store-search flags or stock |
| `store_search` | Optional boolean | Opt in to generic retailer searches; defaults to false and is not inherited from parents |
| `store_links` | Optional array of records | Direct product links, each with a nonblank single-line `name` and absolute HTTP(S) `url`; offered independently of `store_search` |

Omit unused optional fields. A prepared ingredient such as simple syrup or honey syrup can include its own instructions, independent of any cocktail recipe. These instructions describe ingredient preparation, not a one-drink serving; use explicit ratios and units in the text.

Store URLs must not contain credentials or control characters. Direct links retain
file order and precede generated retailer searches. Neither kind of link changes
ingredient identity or availability. See the README's store-link section for an example.

### Mapping rules

* **Aliases mean the same identity.** `triplesec` resolves to `triple-sec`, and `coffee liqeur` resolves to `coffee-liqueur`. Normalize case and accents for lookup while preserving display names.
* **Parents mean category membership.** `cointreau` → `triple-sec` → `orange-liqueur` → `liqueur`; `kahlua` → `coffee-liqueur` → `liqueur`. A branded product is not an alias for its entire category.
* **Substitutions are directional suggestions, not equivalence.** A record on bourbon pointing to Scotch describes a possible variation with caveats; it does not make an exact bourbon search match Scotch. Reverse substitutions must be recorded explicitly when appropriate.
* **Recipe alternatives are local choices.** An alternative written into a recipe is approved for that recipe; catalog substitutions are general advice that must be considered in context.
* Parent and substitution targets must reference existing ingredient IDs. Parent relationships must be acyclic; substitution relationships can be reciprocal.
* Do not collapse standard Cynar and Cynar 70 into one identity or invent automatic amount conversions.

Query methods resolve aliases, traverse parents for explicitly requested category searches, and keep substitutions separate. Similar-drink ranking currently uses weighted exact ingredient overlap with explanations, not substitution expansion.

## Rust loading and validation

The `divebar` crate loads both directories with `Catalog::from_directory(root)` or separately configured paths with `Catalog::from_directories(ingredients, recipes)`. It sorts files by filename and validates identities, unambiguous names/aliases, references, nonblank ingredient advice, taxonomy cycles, decimal amounts, the six-ingredient limit, and supported units before constructing its index. TOML deserialization rejects unknown fields.

`Catalog::validate_directories(ingredients, recipes)` performs a full diagnostic pass instead of fail-fast loading. Its `ValidationReport` counts encountered files and contains path-bearing `ValidationIssue` entries for all independently detectable failures. Syntax-invalid documents cannot provide semantic records, but do not prevent checks on the remaining files. The CLI validator uses this aggregate API.

`Ingredient`, `Recipe`, `RecipeIngredient`, and `Substitution` support Serde serialization and deserialization. Deserializing one record checks its shape; cross-record references and semantic constraints are checked by catalog construction.

`Catalog::recipes_by_ingredient(id)` returns recipes containing that exact ID as a primary ingredient or explicit recipe alternative. Results follow catalog order and never repeat a recipe for the same query.

## Optional inventory text files

`Inventory.txt` is a separate local input, not a TOML entity and not part of the catalog's source of truth. Each nonblank, non-comment line is one exact canonical ingredient ID. Lines starting with `#` after whitespace are comments; duplicates are ignored. Display names and aliases are not accepted as inventory identifiers.

`Inventory` validates references and precomputes the parent categories that on-hand products satisfy. `can_make(recipe)` requires every ingredient or explicit alternative to be available. Parent matching is directional and does not follow substitutions. These files do not imply quantities, stock consumption, or automatic ingredient preparation.

For editing, `InventoryDraft` recognizes an exact known ID alone after `#` as a
partial selection (for example, `# gin`). All other comment lines are preserved
as notes. Active entries win over duplicate partial entries. Saving retains
notes first, then writes sorted active/partial IDs. Partial entries remain
comments and never satisfy recipe availability.

The CLI discovers `Inventory.txt` in the current working directory, independently of recipe and ingredient paths; its flags/environment can override or disable that file. Catalog validation never depends on inventory.
