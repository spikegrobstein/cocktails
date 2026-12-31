# Cocktail database and browsing tools

> **Roadmap, not a description of every current feature.** README.md documents
> shipped commands and interactions; FORMAT.md defines the implemented schema.
> Sections below describing glass queries, combined filters, richer similarity,
> imports, or web interfaces are proposals, not supported capabilities.

## Goal

Build a personal cocktail database with a normalized ingredient model and shared Rust query logic, delivered in this order:

1. Data format, loading, validation, and queries in a Rust library.
2. Command-line search and recipe display.
3. A Ratatui browser.
4. A web frontend.

Support searching by ingredient, keyword, and glass type, plus explainable recommendations for similar drinks. The collection is a recipe box; optional local inventory files filter availability without changing recipe definitions or tracking quantities.

The Rust workspace lives in this repository alongside the recipe data. There are 246 recipes in `recipes/` and 183 ingredient definitions in `ingredients/`; see `FORMAT.md` for the current format and `SOURCES.md` for provenance.

### Implemented foundation

* A root Cargo workspace with the `divebar` library in `crates/divebar/`.
* Documented `Ingredient`, `Recipe`, `RecipeIngredient`, `Substitution`, `Catalog`, and error types in separate modules.
* TOML loading, semantic validation, and an immutable in-memory catalog with an exact ingredient-ID index, including explicit recipe alternatives.
* Tests for serialization, validation, filesystem failures, index behavior, and the checked-in collection.
* Shared ingredient text search and alias resolution, optional subtype expansion, fuzzy recipe-name search, and explainable weighted-overlap similarity.
* A `divebar-cli` workspace member with the `divebar` executable, Clap derive subcommands, four output formats, full-catalog validation, overview stats, and optional inventory filtering.
* Independent cwd-relative ingredient, recipe, and inventory paths with separate flags/environment overrides.
* The `divebar-tui` Ratatui browser with fuzzy discovery, ingredient drill-down, detail links, similarity, session history, themes, mouse support, viewport paging, and aligned keyboard help.
* An inventory editor with checked/partial states, snapshot views, filename editing, and confirmed atomic saving.
* Shared 80 × 20 minimum viewport guidance and reproducible synthetic-data screenshots.

Glass metadata/search, combined ingredient filters, richer flavor/structure/proportion similarity, and the web interface remain planned work.

## Design principles

* Store recipe ingredients as ordered records, never numbered fields.
* Separate recipes, ingredient identity, ingredient relationships, and presentation.
* Distinguish equivalent names from specific products and possible substitutions.
* Keep interfaces thin: matching and ranking belong in a shared Rust library.
* Prefer a local, reproducible database over a server dependency.
* Preserve provenance and editorial changes rather than silently overwriting recipes.
* Start with deterministic search and similarity; no embeddings or external AI service required.

## Recommended architecture

Start with TOML loaded into validated Rust structs and queried in memory. At roughly 500 recipes, straightforward scans and lookup maps should be sufficient. SQLite is an optional future backend if scale, full-text search, or concurrent editing warrants it.

Keep human-edited source data in version-controlled TOML files. The files provide persistence; the in-memory catalog provides querying. Keep loading separate from query behavior without introducing a speculative backend abstraction.

Suggested eventual workspace:

```text
Cargo.toml
crates/
  divebar/               # Existing types, validation, TOML loading, and indexed catalog
  divebar-cli/           # Existing Clap CLI and executable named divebar
  divebar-tui/           # Existing Ratatui browser and inventory editor
  divebar-web/           # Proposed Axum server and server-rendered pages
ingredients/
  gin.toml
  triple-sec.toml
  simple-syrup.toml
data/
  glasses.toml
  tags.toml
recipes/
  negroni.toml
  boulevardier.toml
imports/                # Source snapshots, only where storage is permitted
```

Keep the initial domain and loading logic in `divebar`; add each interface crate when its phase begins. Split libraries only if a concrete boundary warrants it.

Suggested dependencies: `serde` and `toml` initially, then `clap` and `ratatui`/`crossterm` for their interface phases. Add `axum` and a Rust template library such as `askama` for the web phase. Pin compatible versions when implementing.

For the web server, load the catalog once and share it across requests with `Arc<Catalog>` rather than loading a separate copy per user.

## Ingredient identity and matching

### Different relationships need different meanings

| Relationship | Example | Behavior |
| --- | --- | --- |
| Alias | coffee liqeur → coffee liqueur | Same canonical ingredient; spelling correction or alternate name |
| Product/type | Kahlúa → coffee liqueur | Product satisfies a generic requirement, not vice versa |
| Product/type | Cointreau → triple sec → orange liqueur | Preserve the specific product and its broader categories |
| Category | bourbon → whiskey; Scotch → whiskey | Broad searches include descendants |
| Substitution | bourbon ↔ rye; bourbon ↔ Scotch | Optional, contextual, potentially directional; not identity |

Do not make “Kahlúa” an alias of “coffee liqueur,” or “Cointreau” an alias of “orange liqueur.” That would lose information and imply that every orange liqueur is an exact replacement for Cointreau.

Likewise, bourbon and Scotch are both whiskey, but a smoky Scotch should not automatically satisfy an exact bourbon query.

Model ingredient categories as a directed acyclic graph rather than enforcing a single parent: an ingredient can belong to multiple useful categories. Validate against cycles.

Keep branded products and materially different versions separate. For example, Cynar and Cynar 70 share a product family but are not aliases; their different strengths can affect recipes.

### Explicit matching modes

* **Exact:** canonical identity after alias resolution.
* **Category:** include descendants of the requested ingredient/category.
* **Related:** additionally consider reviewed substitutions, with lower scores and an explanation.

Default ingredient search to category matching. Never enable substitutions silently.

Searching for `coffee liqueur` includes recipes calling for Kahlúa. Searching for `Kahlúa` can also surface recipes calling for generic coffee liqueur, but marks those as “product satisfies generic requirement,” not exact matches. A Kahlúa query does not automatically include recipes explicitly requiring another branded coffee liqueur.

Normalize case, whitespace, punctuation, and accents for lookup while preserving display names. Maintain curated spelling aliases. Offer fuzzy suggestions for unknown text rather than silently accepting an uncertain match.

## Proposed normalized schema

All entities have stable IDs, with unique human-readable slugs where appropriate. Relationships reference IDs, not display names. The following is a logical model for future query metadata, not a requirement to create SQL tables or one file per relationship. The current recipe-file format is documented in `FORMAT.md`.

| Entity / relationship | Purpose / important fields |
| --- | --- |
| `ingredients` | Canonical name, slug, kind (category, generic, product), optional ABV and description |
| `ingredient_aliases` | Alternate lookup names mapped to ingredients |
| `ingredient_parents` | Child → parent category edges |
| `ingredient_substitutions` | Directed pair, context, suitability score, explanatory note |
| `glasses` | Canonical glass names and descriptions |
| `glass_aliases` | Rocks / old-fashioned glass, etc. |
| `drinks` | Cocktail concept: name, slug, description |
| `drink_aliases` | Alternate drink names |
| `recipes` | Concrete specification belonging to a drink; title, notes, preferred-version flag; quantities make one drink by convention |
| `recipe_ingredients` | Recipe, position, ingredient, amount, unit, preparation, optional flag, role |
| `recipe_steps` | Recipe, position, instruction text |
| `recipe_glasses` | Recipe → glass, with preferred/alternative designation |
| `tags` / `recipe_tags` | Controlled descriptors and associations |
| `families` / `recipe_families` | Curated structural families such as Negroni-style or sour |
| `sources` / `recipe_sources` | Attribution, source URL, external ID, retrieval date, usage/license notes |

Keep recipes distinct from drink concepts: an equal-parts Boulevardier and a whiskey-forward Boulevardier can coexist without being duplicate drinks. A Cynar 70 adaptation can be a separate specification instead of overwriting a regular-Cynar recipe.

Ingredient roles can include base, bitter, fortified wine, sweetener, citrus, modifier, lengthener, and garnish. Store roles per recipe ingredient: the same ingredient can play different roles in different drinks.

### Quantities and instructions

* Store quantities as decimal strings in TOML, never fraction notation. Parse exactly in Rust; fraction formatting belongs to the display layer.
* Support exact amounts, ranges, and qualitative amounts such as “to top.”
* Use a controlled unit vocabulary: fluid ounce, milliliter, dash, drop, teaspoon, leaf, piece, etc.
* Preserve original amount text and units alongside parsed values when importing.
* Distinguish fluid ounces from weight ounces; only convert compatible units.
* Do not pretend a dash, leaf, or splash has a universal milliliter conversion.
* Represent garnish as an ingredient role and optionality, not an unsearchable instruction.
* Treat ice as a preparation detail unless it is actually a measured recipe component.
* Preserve ordered, readable instructions; don't attempt a full instruction language in v1.

## Search behavior

### Ingredients

Support all/any matching, exclusions, and explicit exact/category/related modes.

Multiple ingredient filters mean AND by default. Exclusions use the selected identity/category rules, never speculative substitutions. Optional ingredients and garnishes do not satisfy required-ingredient filters unless explicitly requested.

Return match explanations, especially for brand/category matches and substitutions. Show ambiguity candidates when an ingredient name cannot be resolved uniquely.

### Keywords

Search normalized drink names and aliases, recipe titles, descriptions, ingredient names and aliases, tags, and notes in memory. Include instructions at lower relevance. Start with deterministic token/text matching; add a dedicated full-text index only if needed.

Rank names and aliases highest, followed by tags and ingredients, then descriptions/notes/instructions. Exact name matches should outrank incidental mentions.

Use curated tags for concepts such as bitter, citrusy, coffee, stirred, and shaken. Do not automatically claim a drink is sweet or smoky merely because its text contains that word.

Combine keyword, ingredient, and glass filters in one query. Collapse multiple matching specifications into a drink result while exposing the matching recipes.

### Glasses

Resolve aliases to canonical glasses. Preserve meaningful distinctions: a coupe and a martini glass may both be acceptable for a recipe, but they are not necessarily aliases.

## Similar-drink ranking

Start with a deterministic weighted score, not a black box:

1. Ingredient overlap, distinguishing exact matches from category-level matches.
2. Recipe structure: ingredient roles and curated cocktail family.
3. Comparable proportions where quantities have compatible volume units.
4. Preparation method and curated flavor tags.

Glass type is a filter or a weak tie-breaker, not a primary signal of flavor similarity.

Use weighted overlap rather than counting all shared ingredients equally. Simple syrup should carry less identifying weight than Campari; optional garnishes and ice should not drive similarity.

For example, Negroni and Boulevardier share Campari, sweet vermouth, a stirred preparation, and a Negroni-style structure. Their gin/whiskey difference should lower the score without hiding the relationship. Kingston Negroni should appear nearby for the same reason.

Keep three concepts separate:

* **Identity:** are these the same ingredient?
* **Search compatibility:** does this product or category satisfy the requested filter?
* **Similarity:** how much does this shared ingredient or structure contribute to relatedness?

Compute recipe-to-recipe similarity first, then group by drink and return the best matching specification. Exclude the source drink by default.

Return a score breakdown and a plain-language explanation, such as “shares Campari and sweet vermouth; same stirred family; different base spirit.” Scores are ranking signals, not percentages of guaranteed similarity.

Initially calculate candidates on demand; optimize or precompute only after measuring performance. The current implementation uses weighted ingredient overlap; the additional role/family/proportion signals above remain future enhancements.

## CLI shape

Illustrative commands; finalize naming during implementation:

```sh
divebar ingredients list
divebar ingredients search "coffee liqeur"
divebar ingredients recipes campari
divebar recipes using whiskey --include-subtypes
divebar recipes list
divebar recipes search negrnoi
divebar recipes show boulevardier
divebar recipes similar negroni
divebar --output plain validate
divebar overview
```

Support readable terminal output and `--json` with actual arrays and nested records. Keep stdout machine-readable in JSON mode; diagnostics go to stderr. Define stable exit codes and deterministic tie-breaking.

The implemented CLI uses independently configured `--ingredients-dir` and `--recipes-dir` paths, defaulting to cwd-relative directories. Optional `Inventory.txt` is discovered in cwd independently, with its own path and disable overrides. See README for the exact environment variables. Missing or invalid data never triggers automatic network access.

## Data acquisition and editing

Use the existing curated recipes in this repository. They are small enough to review carefully and provide useful test cases.

The Markdown-to-TOML conversion preserves recipe names, ingredient amounts and choices, instructions, descriptions, notes, and source links. TOML replaces the recipe Markdown files; the README links directly to the new files. Glasses and other metadata not explicitly captured in the originals still need curation rather than silent guesses.

Evaluate TheCocktailDB as an optional import source, not the internal data model:

* Check current API access rules and permissions for caching, redistribution, attribution, and commercial use before bulk acquisition.
* Import only permitted data; don't assume a public endpoint grants redistribution rights.
* Keep any `strIngredient1` / `strMeasure1` handling confined to an adapter that emits ingredient arrays.
* Preserve source identifiers and original field values for diagnosis where permitted.
* Flag ambiguous ingredients and unparsable quantities for review.
* Deduplicate by source ID for repeat imports; use names as review hints, not automatic merge keys.
* Stage upstream updates for review so imports don't overwrite local edits.
* Defer images until permissions, storage, and attribution are addressed.

Keep canonical recipe/ingredient editing file-based. The existing TUI edits local
inventory, not catalog definitions. A web browser, catalog editor, and synchronization
remain future work.

## Delivery phases and acceptance criteria

### 1. Data format and query library

* Establish workspace, data format, TOML loading, validation, and an in-memory catalog.
* Use the curated collection, with representative tests for Negroni, Boulevardier, Kingston Negroni, Sin Cyn, coffee drinks, and Cynar 70 adaptations.
* Build ingredient taxonomy, aliases, glasses, and quantity handling.
* Validate unique IDs, ingredient references, taxonomy cycles, ingredient order, amounts, and preferred specifications.
* Implement ingredient, keyword, and glass queries as library functions before introducing an interface.

**Done when:** the source files load into a validated catalog, and taxonomy and query behavior have automated tests.

### 2. CLI

* Implement show, ingredient search, keyword search, glass filters, JSON output, and ingredient lookup.
* Reuse the query library and review any missing structured metadata in the seed collection.
* Document setup and common queries.

**Done when:** every indexed recipe can be displayed and all requested search filters compose correctly.

### 3. Explainable similarity

* Implement ingredient/role/family/proportion scoring.
* Add a small human-reviewed set of expected neighbors and counterexamples.
* Tune against that set and expose explanations.

**Done when:** Negroni, Boulevardier, and Kingston Negroni rank as related for understandable reasons, while sharing a glass or syrup alone does not dominate.

### 4. Ratatui browser

* Search/filter pane, result list, recipe detail, and similar-drinks view.
* Keyboard navigation, scrollable instructions, and clear match explanations.
* Reuse the same application queries and result types as the CLI.

**Done when:** all CLI browsing/search capabilities are available without duplicating domain logic, and terminal state is restored on exit/error.

### 5. Web frontend

* Start with server-rendered Axum pages; no separate JavaScript application required.
* Add recipe pages, combined filters, ingredient browsing, and similarity explanations.
* Use shareable URLs and a responsive, accessible layout.
* Expose a small versioned JSON API using the same result types if needed.

**Done when:** the same query yields consistent results across CLI, TUI, and web.

### 6. Optional external imports and scale

* Add TheCocktailDB adapter only after reviewing its current terms.
* Add import review, provenance, and update/conflict reporting.
* Benchmark search and similarity against the expanded collection.

**Done when:** repeat imports are idempotent and cannot silently destroy local curation.

## Tests that define the intended behavior

* `coffee liqeur` resolves through a curated alias; accent/case variants of Kahlúa resolve consistently.
* A coffee-liqueur category search finds both generic and Kahlúa-specific recipes.
* A Cointreau query finds applicable generic triple-sec/orange-liqueur recipes with compatibility labels, but does not claim Grand Marnier is identical.
* A whiskey query includes bourbon, rye, and Scotch descendants.
* An exact bourbon query excludes Scotch; related mode may surface it with a substitution explanation.
* Cynar and Cynar 70 remain distinct product identities.
* Multiple ingredient filters intersect correctly; exclusions and optional ingredients behave consistently.
* Glass aliases work without merging distinct glass types.
* Keyword ranking prioritizes names over incidental instruction text.
* Similarity is stable, explainable, and robust to recipe scaling and reordered ingredient records.
* Invalid source data fails with file/field context rather than producing a partial catalog.
* Reloading or repeating an import doesn't create duplicate recipes.

## Confirmed decisions

* The Rust workspace will live in this repository alongside the recipes and data.
* Recipes are human-readable TOML files under `recipes/`, browsable directly on GitHub.
* Each ingredient has its own TOML file under `ingredients/`, with display names, aliases, parent categories, contextual substitutions, and optional preparation instructions.
* Delivery proceeds from data/query library to CLI, then Ratatui, then web.

## Defaults for future work

Recommended defaults:

1. **TOML source → in-memory Rust catalog**, with SQLite deferred unless needed.
2. **Local-first, single-user catalog browsing**, with local inventory editing already implemented.
3. **Curated taxonomy and explicit matching modes**, not automatic equivalence between related spirits.
4. **Existing recipes first; optional external import later.**
5. **Server-rendered Rust web frontend first**, rather than a full client-side application.

Authentication, quantity-based stock management, shopping lists, nutrition, image hosting, account sync, and collaborative editing remain outside the initial scope. Optional inventory-based availability filtering is implemented.
