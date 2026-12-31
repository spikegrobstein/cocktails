# Divebar colorschemes

Colorschemes are **data-only TOML plugins**: no code, shell commands, downloads, or
external services are involved. A plugin supplies a complete palette through the
same loader used for built-ins. Paths are local; relative paths resolve from the
process's current working directory, independently of catalog paths.

## Built-ins

* `tokyonight`: Tokyo Night's dark **Night** variant (the default).
* `catppuccin`: Catppuccin's dark **Mocha** variant.

The built-in files live in [`crates/divebar-tui/colorschemes/`](crates/divebar-tui/colorschemes/).
They are valid examples of the public plugin format.

## Selecting a scheme

```sh
divebar colorschemes
divebar colorscheme --output json
divebar color --output plain
divebar --colorscheme tokyonight
divebar interactive --colorscheme catppuccin
divebar --colorscheme ./my-theme.toml --color-depth truecolor
```

`colorschemes` (aliases `colorscheme` and `color`) lists registered built-ins in
alphabetical order, marks the default, and supports pretty/plain/JSON/TOML output.
It does not require catalog or inventory files. Explicit local theme files are
not automatically discovered or included in this list.

`--colorscheme NAME_OR_PATH` defaults to `tokyonight`; `DIVEBAR_COLORSCHEME`
provides an environment default. Explicit CLI values win. Built-in names are
exact and case-sensitive; other values are treated as local file paths.

`--color-depth auto|truecolor|256|16` (environment: `DIVEBAR_COLOR_DEPTH`) defaults
to automatic detection. Use an explicit depth when terminal hints are incomplete.
`--color never` and automatic `NO_COLOR` policy still win over depth settings.
These theme options affect the interactive browser and standard `pretty` output.
Plain, JSON, TOML, and help/version never load theme files. An invalid selected
file fails before raw mode or pretty rendering, even when colors are disabled.
The `colorschemes` listing ignores custom file paths so it remains available to
recover from broken configuration (built-in selections still style that list).
There is no automatic directory scan,
network fetching, or fallback to another scheme on a plugin error.

## Version 1 format

Copy this complete example into a UTF-8 file such as `my-theme.toml`:

```toml
version = 1
name = "My Theme"

[colors]
background = "#1a1b26"
foreground = "#c0caf5"
muted = "#737aa2"
border = "#414868"
accent = "#7aa2f7"
title = "#bb9af7"
link = "#73daca"
selection_background = "#292e42"
selection_foreground = "#c0caf5"
success = "#9ece6a"
error = "#f7768e"
```

All fields and roles are required. Unknown fields, duplicate TOML keys, unsupported
versions, invalid hex strings, and blank/control-containing names are errors.
Colors must be quoted `#RRGGBB` sRGB values; hex digits are case-insensitive.
Named colors, shorthand hex, transparency, inheritance, and executable hooks are
not supported. Comments are welcome for author credits and attribution.

| Role | Used for |
| --- | --- |
| `background` | Content and overlay backgrounds; tab-strip chrome is an exception described below |
| `foreground` | Main text |
| `muted` | Secondary metadata/status text |
| `border` | Unfocused panel borders |
| `accent` | Focused borders, section headings, and keyboard legend |
| `title` | Ingredient and recipe titles |
| `link` | **All** linked names and URLs, regardless of target type |
| `selection_background` | Selected list-row background |
| `selection_foreground` | Selected list-row text |
| `success` | Positive inventory status |
| `error` | Missing supplies and nonfatal errors |

The app name and unused tab-strip space deliberately use black rather than the
palette background. Active tabs use the content background; inactive tabs use
the selection surface with dimmed text. These reuse existing palette roles, not
additional plugin fields. Monochrome uses emphasis without explicit colors.
Help shortcut cells use bold `accent`; descriptions use normal foreground text.

Choose readable foreground/background pairs and a `link` color distinct from
`accent` (section headers). Both built-ins do this. Links use bold rather than underlining, and
focused links invert **only their linked text**, not bullets or surrounding
metadata. A theme cannot alter keyboard bindings, link targets, catalog data, or
availability behavior.

## Library loading

`divebar_tui::Colorscheme::load("tokyonight")` loads a built-in.
`Colorscheme::load("./my-theme.toml")` loads a plugin. Built-in names are reserved;
use `./tokyonight` to select a local file literally named `tokyonight`.
Malformed or missing plugins produce errors rather than silently changing themes.

When adding another built-in, use this same schema, retain its palette's
attribution in comments, and add validation/round-trip tests.

## Terminal capability

`Theme` converts the palette to RGB, 256-color, 16-color, or monochrome styles.
Automatic detection recognizes `COLORTERM=truecolor`/`24bit`, direct-color and
Kitty `TERM` values, and Windows Terminal's `WT_SESSION`. A `256color` `TERM`
uses indexed colors; other terminals conservatively use 16 colors. Fallback
mapping uses nearest sRGB distance, with stable tie-breaking.

Indexed conversion uses xterm's fixed cube/grayscale entries (16–255), avoiding
the user-configurable first sixteen slots. Actual ANSI-16 hues depend on the
terminal's own palette. Monochrome preserves bold/reverse-video focus
without setting foreground/background colors. A colorscheme cannot override the
user's no-color policy.
