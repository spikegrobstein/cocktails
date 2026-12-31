# Cocktails

An everyday recipe box, biased toward the kinds of bottles we tend to keep around—not a record of what's currently on hand.

246 cocktails, each serving one and using no more than six ingredients, excluding ice. House-style drinks and ingredient adaptations are identified in their recipe notes. See [SOURCES.md](SOURCES.md) for provenance and the distinction between references and exact specifications.

Recipes live in [`recipes/`](recipes/) as human-readable TOML files. See [FORMAT.md](FORMAT.md) for the data format and editing conventions.

Ingredient display names, aliases, categories, substitution notes, and preparation instructions live in [`ingredients/`](ingredients/), with one TOML file per ingredient.

Browse the complete [drink and ingredient index in DRINKS.md](DRINKS.md).

## Recipe conventions

 * Simple syrup is **1:1 sugar to water**. Dissolve equal amounts and cool before using.
 * Juices are freshly squeezed unless otherwise specified.
 * "Aromatic bitters" means Angostura-style bitters; orange bitters are specified separately.
 * Check each recipe's Cynar reference: **Cynar (16.5% ABV)** and **Cynar 70 (35% ABV)** are separate ingredients, not exact substitutes.
 * Jamaican rum measures assume roughly **40–46% ABV rum**, not an overproof bottling.
 * Keep opened vermouth refrigerated.
 * Club soda is unsweetened sparkling water; tonic and ginger ale aren't direct substitutes.
 * For uncooked egg drinks, use pasteurized eggs or egg whites. Alcohol does not reliably make raw egg safe.

## Mixing notes

 * **Shake** citrus drinks with ice for about 10–15 seconds, then strain.
 * **Stir** spirit-only drinks with ice for about 20–30 seconds, then strain.
 * **Build** fizzy drinks in the serving glass. Add soda, tonic, ginger ale, ginger beer, or prosecco last; never shake carbonation.
 * A fine strainer helps keep mint and basil bits out of the glass.
 * For stronger or sweeter liqueurs, adjust syrup to taste on the next round.

## Rust library

The root Cargo workspace contains [`divebar`](crates/divebar/), a library for loading, validating, and querying the TOML catalog; [`divebar-cli`](crates/divebar-cli/), which builds the `divebar` executable; and [`divebar-tui`](crates/divebar-tui/), which provides the Ratatui browser and inventory editor. Each type has its own source file.

```rust
use divebar::Catalog;

fn main() -> Result<(), divebar::CatalogError> {
    let catalog = Catalog::from_directory(".")?;
    for recipe in catalog.recipes_by_ingredient("campari") {
        println!("{}", recipe.name);
    }
    Ok(())
}
```

The base ingredient index uses exact IDs and explicit recipe alternatives. Separate library methods resolve names/aliases, search ingredient text, search recipe names fuzzily, optionally expand categories, and rank similar drinks. Catalog lists remain read-only so indexes cannot become stale.

From the repository root:

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo doc --workspace --no-deps
cargo run -p divebar-cli -- --output plain validate
```

Public API documentation is required by the crate's `deny(missing_docs)` lint. Tests cover data types, validation, loading errors, index behavior, TOML round trips, and collection consistency.

## Command-line browser

### Subcommand map

```text
divebar
├── interactive                         keyboard browser; default without a subcommand
├── inventory [FILENAME]                 edit active/partial ingredient stock interactively
├── colorschemes                        aliases: colorscheme, color — list built-in palettes
├── ingredients                         alias: ingredient
│   ├── list                            alias: ls — list known ingredients
│   ├── search <QUERY>                  search names, aliases, and descriptions
│   ├── show <INGREDIENT>               show details and preparation instructions
│   └── recipes <INGREDIENT>            aliases: recipe, drinks — find drinks using it
├── recipes                             alias: recipe
│   ├── list                            alias: ls — list cocktails
│   ├── search <QUERY>                  fuzzy search by cocktail name
│   ├── show <RECIPE>                   show a recipe and similar drinks
│   ├── using <INGREDIENT>              find drinks using an ingredient
│   └── similar <RECIPE>                rank related cocktails
├── overview                            show version and collection/availability counts
├── validate                            report all detectable catalog errors
└── help [COMMAND]                      show help without loading the catalog
```

| Where | Useful options |
| --- | --- |
| `ingredients list` / `ingredients search` | `--histogram`, `--sort alpha\|reversed\|use` |
| Either `search` command | `--limit N` (default: 20) |
| `ingredients recipes` / `recipes using` | `--include-subtypes` to include category descendants |
| `recipes show` | `--no-similar`, `--similar N` (default: 5), `--similar-show-details` |
| `recipes similar` | `--limit N` (default: 5), `--similar-show-details` |
| Noninteractive output | `-o pretty\|plain\|toml\|json` |
| Every command | `--color auto\|always\|never`, `--help` |

Ingredient arguments accept IDs, display names, or aliases. Recipe detail/similarity arguments accept exact IDs or names; use `recipes search` for typo-tolerant lookup. Inventory filtering applies unless disabled, while `validate` always checks the entire catalog. Data-directory and inventory overrides are listed below.

### Interactive browser

Run `divebar` or `divebar interactive` (through Cargo: `cargo run -p divebar-cli -- interactive`).
The Ratatui browser requires terminal input and output; use the other subcommands for pipes or structured output. `--output` does not change the interactive display. `--color never` disables its colors.

#### Screenshots

Actual app frames in Tokyo Night, with inventory filtering disabled:

![Ingredient browsing, matching drinks, and recipe details with side scrollbars](docs/screenshots/browser.png)

<details>
<summary>Recipe details, keyboard help, inventory editing, and resize guidance</summary>

![Full-screen Negroni recipe with ingredient and source links](docs/screenshots/recipe.png)

![Scrollable keyboard-help modal listing the full browser controls](docs/screenshots/help.png)

![Inventory editor showing checked, unchecked, and partial stock](docs/screenshots/inventory.png)

![Centered resize guidance with arrows and the minimum 80 columns by 20 rows](docs/screenshots/resize.png)

</details>

The inventory image uses a synthetic example, not a private inventory file.
[Screenshot regeneration instructions](docs/screenshots/README.md).

Start with ingredients on the left and ingredient information on the right. Press `r` to open a third column: recipes for the selected ingredient in the center, recipe details on the right. Press Enter on a recipe to open its full-screen modal. Escape closes the modal; another Escape returns from recipe selection to ingredients.

Ingredients and Recipes are numbered tabs: click a tab or press `1` / `2` to
switch. The active tab shares the content background; the inactive tab is dimmed.
The app name and unused tab-strip space sit on black, while `--color never`
distinguishes tabs using emphasis alone.

Both interactive views need at least **80 columns × 20 rows**. Smaller windows
show centered resize guidance instead of clipped panels. Resizing back restores
the current view; edits and navigation are paused while it is too small, and
Ctrl+c remains available to exit.

The footer shows just the essential contextual actions: selection, Enter,
search, sorting, stores when available, quit, and `?` help. Less frequent
shortcuts still work but live in the help reference instead of crowding the
legend. The help modal supports arrows, Page Up/Down, Home/End, and the mouse
wheel, and preserves the underlying tab, search, selection, scroll, and dialogs.
While typing a search or filename, `?` remains literal text. Ctrl+c still exits
immediately, including from help.

Help uses aligned **Key** and **Action** columns, with bold, accented shortcuts
and normally styled descriptions. Each column wraps independently on narrower
screens. The reference covers keyboard controls and exit behavior without
displaying mouse instructions.

| Key | Action |
| --- | --- |
| Left click on an ingredient/recipe list row | Select that item and update its details |
| Left click on linked text or a chooser entry | Follow that link or open the selected recent item |
| `1` / `2` | Browse ingredients / recipes |
| `↑` / `↓` or `k` / `j`, Home / End | Select an item, or jump to the first / last |
| `r` / `→` / Enter on an ingredient | Browse its recipes |
| Enter on a recipe | Open the full-screen recipe |
| `/` | Edit a live fuzzy search in the focused list |
| Enter / Escape during search | Apply / cancel; Ctrl+u clears the query |
| Ctrl+j / Ctrl+k during search | Select next / previous without changing the query |
| `s` / `S` | Cycle sorting / reverse the order |
| Tab / Shift+Tab | Focus detail links and move to the next / previous link |
| `↑` / `↓` or `k` / `j` in details | Cycle links, wrapping at either end |
| Enter in details | Follow the selected ingredient/drink or open its web source |
| PgUp / PgDn | Move the focused list or scroll details by one full viewport; also works in searches and choosers |
| Scroll wheel over a pane | Scroll that list, detail panel, or chooser by three rows |
| `c` in ingredient browsing | Toggle category descendants in recipe matches and use counts |
| `f` in ingredient browsing | Toggle hiding ingredients with zero matching drinks |
| `a` with a loaded inventory | Toggle availability filtering |
| Escape | Close modal, return to ingredients, or clear the current filter |
| `q` / Ctrl+c | Quit (while typing a search, use Ctrl+c) |
| Shift+[ / Shift+] (`{` / `}` on a US keyboard) | Back / forward through explicitly opened ingredients and recipes |
| Shift+H | Open / close the centered recently viewed chooser |
| `^` on an ingredient view or focused recipe ingredient | Open its product/store-search links |
| `?` outside text entry | Open the scrollable keyboard-help modal; Esc, `?`, Enter, or `q` closes it |

Navigation history lasts for the current session, saves ingredient/recipe scroll positions and link focus, and does not record passive list selection or URL opening. Opening a different item after going back discards the forward branch. Search editing keeps priority over history shortcuts.

New full-screen detail views have no link selected. Down/Tab selects the first link; Up/Shift+Tab selects the last. Further movement wraps without deselecting. In list browsing, Tab enters detail-link focus; Escape returns to the list. Focused links use reverse video and automatically scroll into view. Ingredient links open their own detail view without changing list filters or treating substitutions as equivalents. HTTP(S) source links open the system browser through the cross-platform `webbrowser` crate; failures are shown in the TUI.

Vim aliases are intentionally omitted from the on-screen legend: `h`/`l` mirror Left/Right wherever those arrows act, alongside `j`/`k` and Ctrl+j/Ctrl+k in search. Search mode treats ordinary letters and braces as query text. History uses Shift+[ / Shift+] rather than Ctrl+[ (which conflicts with Escape in traditional terminals); Escape keeps its dismissal behavior.

Recently viewed lists explicitly opened recipes and ingredients, newest first without duplicates, for the current session. Use arrows or Tab/Shift+Tab to choose, Enter to reopen, and Escape to dismiss without navigating. It remains separate from back/forward history: dismissed choosers do not discard the forward branch, and items on discarded branches remain in recents. Plain `h` remains a Left-arrow alias, not the history-popup key.

A context-sensitive key legend stays centered at the bottom on one or two lines. Whole key/action hints stay together; narrow terminals use shorter labels rather than splitting hints. Searches include fuzzy names, ingredient aliases, category relationships, and directional substitution suggestions; these are discovery aids, **not** ingredient equivalence or proof of availability. Recipe searches also match their ingredients and explicit alternatives. Results retain the selected name/count ordering. Each list keeps its own search and sorting state.

Detail panels and full-screen recipes emphasize titles and section headings in bold, using a shared semantic palette for the whole screen. Tokyo Night is the default; Catppuccin Mocha and local data-only palettes use the format in [COLORSCHEME.md](COLORSCHEME.md). Truecolor is used when terminal hints advertise it, with 256/16-color fallbacks. `--color never` keeps bold emphasis without setting foreground/background colors.
The interactive browser displays names rather than internal catalog IDs, including in modal titles and similar-drink links.
Ingredient references, explicit alternatives, category/substitution references, similar drinks, and HTTP(S) sources all use **one shared bold link color**, distinct from section headers in the built-ins. Links are not underlined. Non-URL citations remain ordinary text.
Web sources display only their website hostname; each link still targets its full original URL, including path, query, and fragment.
Mouse capture is enabled only while the TUI is running and restored on exit.
Overflowing lists, wrapped details, and choosers show a themed scrollbar on their
right border. Page size uses visible content rows, excluding borders and table
headers, and follows terminal resizing. Wheel events target the pane under the
pointer, including the pinned ingredient column, without activating links.
Overlays block wheel events from reaching panes underneath.
Single-click list rows to select them; single-click linked text to follow it.
Bullets, quantities, borders, and text outside links do not activate them, and
modals block clicks to the page beneath. Modified clicks are left to terminal
conventions (such as Ctrl/Cmd+click for native OSC 8 links); plain text-selection
behavior depends on the terminal, often using Shift while mouse capture is active.
In terminals supporting OSC 8, those hostnames are clickable (often Ctrl/Cmd+click, depending on terminal settings). Enter still opens the full URL on terminals without hyperlink support. OSC 8 is emitted only by the interactive terminal layer, never embedded in layout text or noninteractive plain/JSON/TOML output.
Link styling and reverse-video selection apply only to the linked name or URL, not bullets, quantities, or surrounding notes. Similar drinks show only names, ordered by similarity; scores stay out of the interactive UI.

Ingredient sorting cycles between name and drink-use count; recipe sorting cycles between name and ingredient count, since recipes have no usage-history data. Counts sort highest first by default; `S` reverses. Availability and subtype settings affect ingredient use counts. More useful future sorts would be missing-supply count and similarity to a selected drink; preparation time would need additional metadata.

The `f` ingredient filter starts on and combines with fuzzy search. When on, it
hides ingredients with zero displayed drink uses under the current availability
and category-descendant settings. The header shows “with drinks only”; toggling
it off restores unused ingredients without clearing search or sorting. Search
entry treats `f` as text, and the inventory editor keeps its separate `f` view chooser.

### Inventory editor

Run `divebar inventory` to edit `Inventory.txt`, or `divebar inventory my-bar.txt`
to choose another file. The positional filename overrides `--inventory-file` /
`DIVEBAR_INVENTORY_FILE`; all paths are relative to the current working directory,
independently of catalog locations. Existing files preload active and partial
selections; missing files start empty. Invalid active IDs are reported before
opening the terminal. `--no-inventory` only disables browsing filters, not editor
loading. Renaming changes the save destination without loading a different draft.

| Key | Action |
| --- | --- |
| `↑` / `↓`, Home / End, PgUp / PgDn | Move through the ingredient list |
| Space / Enter | Toggle checked `[x]` / unchecked `[ ]`; partial becomes checked |
| `-` | Toggle partial `[-]` / unchecked; checked becomes partial |
| `/` | Live fuzzy filter; Enter accepts, Escape cancels, Ctrl+u clears |
| `f` | Choose All, In stock, Not in stock, Partial stock, Booze, or Extras |
| `i` | Open ingredient information with the browser's detail links and navigation |
| `^` | Open the ingredient's product/store-search chooser |
| `r` | Edit the output filename in a modal; Enter accepts, Escape cancels |
| `?` outside text entry | Open inventory help without changing the current dialog or draft |
| Escape / `q` | Offer to save, discard, change filename, or keep editing |
| Ctrl+c | Discard the draft and quit without writing |

Mouse clicks toggle ingredient rows and activate modal choices. Page Up/Down moves
one visible screen of rows; the wheel scrolls three rows only over the list or view
chooser, without changing any stock states. Overflowing lists and short view
choosers show right-side scrollbars. Vim navigation aliases remain available but hidden from the legend.
The editor shares browser themes, mouse capture, links, and terminal restoration.
It requires terminal stdin/stdout; `--output` does not turn it into structured output.

Views combine with the fuzzy query and never discard hidden selections. Stock
views show **explicit** states, not availability inferred from parent categories.
View membership is captured when you choose a view: checking or unchecking an
item leaves it visible in that view, even if its new state no longer matches.
Choosing any view again (including the same one) refreshes membership. Canceling
the chooser or editing the fuzzy query does not refresh that stock snapshot.
Not in stock excludes partial items. Booze/Extras use curated `inventory_group`
metadata in ingredient files, independently of stock and store-search opt-in.

Checked items save as canonical IDs; partial items save as `# ingredient-id` and
do **not** count as available stock. Blank lines and `#` comments are ignored by
normal inventory readers. The editor recognizes a known ID alone after `#` as
partial stock, preserves other comment notes, and writes sorted IDs without
adding implied categories. Saving requires confirmation; replacing an existing
file requires a separate explicit `y` (Enter cancels replacement). Failed saves
retain the editable draft. Writes are atomic, refuse symlinks/directories, and
use private file permissions on Unix. Keep custom inventory filenames untracked
as well; the repository already ignores its default `Inventory.txt`.

### Running commands

Run through Cargo from this directory:

```sh
cargo run -p divebar-cli -- ingredients list
cargo run -p divebar-cli -- ingredients list --histogram --sort use
cargo run -p divebar-cli -- ingredients list --sort reversed
cargo run -p divebar-cli -- ingredients search "coffee"
cargo run -p divebar-cli -- ingredients show triplesec
cargo run -p divebar-cli -- ingredients recipes campari
cargo run -p divebar-cli -- recipes using whiskey --include-subtypes
cargo run -p divebar-cli -- recipes list
cargo run -p divebar-cli -- recipes search negrnoi
cargo run -p divebar-cli -- recipes show negroni
cargo run -p divebar-cli -- recipes similar negroni --limit 5
cargo run -p divebar-cli -- overview
cargo run -p divebar-cli -- validate
```

Or install the executable with `cargo install --path crates/divebar-cli`, then use `divebar` directly.

Singular aliases work throughout: `divebar ingredient ls`, `divebar recipe ls`, and `divebar ingredient recipe gin`. `ls` aliases both `list` subcommands.

Global options work before or after subcommands:

* `--output pretty|plain|toml|json` (`-o`): pretty is the default, with box drawing and terminal color. Plain is simple text; JSON and TOML preserve full records and real ingredient arrays.
* `--color auto|always|never`: controls help, pretty output, and the interactive theme. Auto colors a terminal but not redirected output; `NO_COLOR` disables automatic color. Plain, JSON, and TOML never add styling.
* `--colorscheme NAME_OR_PATH` / `DIVEBAR_COLORSCHEME`: interactive and pretty-output palette, default `tokyonight`; also accepts `catppuccin` or a local TOML plugin. Plain/JSON/TOML stay unstyled. See [COLORSCHEME.md](COLORSCHEME.md).
* `--color-depth auto|truecolor|256|16` / `DIVEBAR_COLOR_DEPTH`: interactive/pretty capability override, default `auto`. Disabled-color policy still wins.
* `--ingredients-dir PATH` / `DIVEBAR_INGREDIENTS_DIR`: default `ingredients/`.
* `--recipes-dir PATH` / `DIVEBAR_RECIPES_DIR`: default `recipes/`.
* `--inventory-file PATH` / `DIVEBAR_INVENTORY_FILE`: override optional inventory discovery.
* `--no-inventory` / `DIVEBAR_NO_INVENTORY=true`: disable availability filtering, even if an explicit inventory path is configured.

**All default and relative paths are interpreted independently against the current working directory.** Ingredient/recipe directory overrides do not relocate `Inventory.txt`. Command-line path options take precedence over their environment variables.

Ingredient queries accept IDs, display names, or aliases. Ingredient text search matches all query words against names, aliases, descriptions, and notes. Recipe name search tolerates typos; `show` requires an exact ID/name rather than guessing.

Ingredient `list` and `search` accept `--sort alpha|reversed|use`: A–Z (default), Z–A, or most-used first with alphabetical tie-breaking. Name ordering ignores case and accents, and sorting happens before search limits.

Add `--histogram` to either operation to display drink-use counts and scaled bars. JSON/TOML add a numeric `recipe_count` to each ingredient instead of drawing bars. Counts are unique recipes using the exact ingredient ID or an explicit recipe alternative, **not** all category descendants. Unused ingredients remain visible with zero counts; active inventory restricts counts to makeable drinks.

Recipe detail includes similar drinks by default, showing only their name, ID, and score. Use `--no-similar` to hide them (`--similar 0` also works), or `--similar N` to change the count. `--no-similar` overrides the count and detail flags.

Add `--similar-show-details` to `recipes show` or `recipes similar` to include the shared-ingredient explanations. JSON/TOML recommendations likewise contain only `id`, `name`, and `score` by default; the flag adds `reasons`, not full nested recipes. Recommendations use discriminatively weighted ingredient overlap—not an opaque promise of matching flavor. Negroni suggestions include Boulevardier.

```sh
cargo run -p divebar-cli -- recipes show negroni --no-similar
cargo run -p divebar-cli -- recipes show negroni --similar-show-details
```

Help/version requests do not require data files. Success exits 0, catalog/lookup/I/O errors exit 1, and invalid command syntax exits 2. Operational diagnostics go to stderr. Validation writes its full report to stdout, including errors, and exits 1 for an invalid catalog; JSON/TOML remain valid structured documents even on validation failure.

## Ingredient store-link metadata

Ingredient files may opt in to liquor-store searches with `store_search = true`.
The default is false, and the flag is not inherited from parent categories.
Direct product links are independent of that flag:

```toml
store_search = true

[[store_links]]
name = "Product at a retailer"
url = "https://example.com/products/example"
```

Store-link names must be nonblank, single-line text; URLs must be absolute HTTP(S)
without credentials or control characters. The catalog loader and aggregate
validator check both. These links do not change availability, substitutions, or
recipe identity. A link never guarantees stock, delivery eligibility, or price.
Enabled searches use the ingredient display name at BevMo, Curiada, Total Wine,
ReserveBar, and The Liquor Barn. Direct product links appear first in file order,
followed by those searches; URLs are constructed locally with encoded query values.
In the TUI, press `^` while viewing an ingredient or focusing its name in a recipe.
Use arrows or Tab/Shift+Tab to select, Enter to open the system browser, and Escape
to dismiss. Direct links work even with `store_search = false`; an ingredient with
neither searches nor direct links shows an explanatory empty menu. Opening menus
or external pages does not alter navigation history or inventory. Retailer delivery
and age restrictions are enforced by the stores, not by this local catalog.

## Optional inventory filtering

Create an **untracked** `Inventory.txt` in the directory where you run `divebar`, containing canonical ingredient IDs, one per line:

```text
gin
campari
sweet-vermouth
jamaican-rum
cynar-70
lime-juice
lemon-juice
simple-syrup
```

Blank lines and whole-line `#` comments are allowed; duplicate IDs are ignored. Unknown IDs are errors with a file path and line number. Missing default inventory is normal and leaves the whole collection visible; a missing explicitly configured file is an error.

When inventory is active:

* Recipe lists, searches, ingredient-based queries, and similar-drink suggestions include only makeable drinks, filtered **before** result limits.
* Ingredient lists/searches include supplies and the broader categories those supplies satisfy.
* Explicit detail views still work for unavailable recipes, and recipe detail labels availability.
* Overview reports total counts plus inventory item and available-recipe counts.
* A product satisfies a generic parent requirement: Kahlúa covers coffee liqueur, Cointreau covers triple sec, bourbon covers whiskey. The reverse is not assumed. General substitutions do not count, and Cynar 70 does not satisfy regular Cynar.
* Every measured requirement or explicit recipe alternative must be supplied. Syrups are not automatically prepared from other supplies; ice is not tracked.

`validate` always checks the **entire catalog**, ignores inventory configuration, and verifies every recipe ingredient/alternative has a definition. It also checks TOML shape, IDs/filenames, decimal amounts, ingredient limits, unambiguous ingredient identities, parent cycles, and substitution references.

Validation collects independent errors across **all files** instead of stopping at the first one. Unreadable or unparsable files contribute diagnostics; semantic checks continue for every successfully parsed record. Counts include all encountered TOML entries, even malformed ones. Reports have stable ordering and include each error's path and message. Normal browsing commands still reject an invalid catalog immediately.

See [AGENTS.md](AGENTS.md) for repository documentation, testing, formatting, validator, Clippy, and atomic-commit requirements.
