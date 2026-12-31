# Repository instructions

## Project

Divebar is a local-first cocktail recipe box and Rust application. Keep shared data, search, similarity, and availability behavior in the `divebar` library so the CLI, Ratatui interface, and future web frontend can reuse it. Optional local inventory files filter results; do not turn recipe definitions into mutable stock records or add shopping-list behavior without a request.

The root is a Cargo workspace. Put each crate under `crates/`; the library is `divebar`, the command-line crate is `divebar-cli`, providing the `divebar` executable, and `divebar-tui` owns Ratatui rendering, input, and terminal lifecycle.

## Interactive interfaces

* Preserve underlying selection, queries, scroll, history, and drafts across help overlays and undersized viewports. Modals must block input to underlying panes.
* Both interactive views require 80 columns × 20 rows; smaller frames show centered resize guidance and suspend edits/navigation while retaining an exit shortcut.
* Keep paging, wheel routing, and scrollbar geometry shared and tested. A thumb represents the visible viewport and reaches the track end at maximum scroll.
* Inventory stock-view membership is a snapshot until a view is reapplied, including reapplying the same view. Editing stock or search must not silently refresh it.
* Keep footer hints concise and whole; put complete keyboard controls in aligned, highlighted help columns. Do not add mouse instructions to the help modal.
* Restore terminal state and mouse capture on exit and error. Respect monochrome and terminal color-depth fallbacks.
* Regenerate affected README screenshots using `crates/divebar-tui/examples/screenshots.rs` and `docs/screenshots/README.md`. Use synthetic inventory only; never read or expose private inventory in captures.

## Rust structure and documentation

* Use one named source file per defined data type. Do not use `mod.rs`: use `name.rs` alongside `name/` for supporting modules.
* The CLI interface belongs in `cli.rs`; subcommands belong under `cli/`, each in its own named module, with supporting files in its named directory.
* Use Clap's derive interface and subcommands.
* Fully document every module, type, enum variant, field, function, method, and private helper with useful Rustdoc. Keep `deny(missing_docs)` enabled for public APIs.
* Use readable vertical spacing: leave a blank line between documented struct fields, enum variants, and module declarations. Keep attributes with the item they describe.
* Separate logical steps inside functions with blank lines (setup, guards, transformations, sorting, output). Group closely related assignments, but avoid walls of uninterrupted code. `cargo fmt` preserves intentional blank lines; it is not a substitute for this readability pass.
* Document errors, matching semantics, ordering, and non-obvious constraints. Do not claim that category membership or substitution means ingredient identity.
* Keep indexed catalog data immutable after construction, or explicitly rebuild indexes when adding mutation.
* Use libraries for terminal styling; plain, JSON, and TOML output must never contain ANSI escapes. Make color controllable and handle redirected output sensibly.

## Recipe and ingredient data

* `recipes/*.toml` and `ingredients/*.toml` are the source of truth and must remain human-readable on GitHub.
* Each file represents one entity; its filename must match its stable kebab-case ID.
* Every recipe makes one drink; do not add a servings field.
* Store quantities as positive decimal strings, not fractions. Fraction formatting belongs in a display layer.
* Keep recipes to six ingredients or fewer, excluding ice.
* Every recipe ingredient and explicit alternative must have an ingredient file.
* Keep display names, spelling aliases, category parents, contextual substitutions, and ingredient preparation instructions in ingredient files.
* Aliases represent identity; parents represent categories; substitutions are directional suggestions with caveats. Keep Cynar and Cynar 70 distinct.
* Preserve notes and attribution. Do not guess missing metadata or silently overwrite local recipes with imported data.
* Update the drink and ingredient indexes in `DRINKS.md` when adding or removing catalog entities; keep the README linked to that index.
* Inventory files contain canonical IDs, one per line. Products satisfy broader categories, never the reverse; substitutions do not establish availability. Keep local `Inventory.txt` private and untracked.
* Resolve default `Inventory.txt`, `ingredients/`, and `recipes/` against the process's current working directory, independently. Support separate command-line and environment overrides for all three paths; never derive inventory location from a catalog path.

## Tests and required checks

Test every feature and changed behavior, including successful cases, errors, boundary conditions, serialization, CLI parsing, exit statuses, all output formats, color behavior, and relevant repository-data invariants. Add regression tests for bugs.

Before **every commit**, run `cargo fmt --all` to apply formatting, then run and address all failures from:

```sh
cargo fmt --all
cargo fmt --all --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items
git diff --check
```

Whenever recipes, ingredients, their format, or validation behavior change, also run:

```sh
cargo run -p divebar-cli -- --output plain validate
```

Do not commit data changes unless the validator passes. Validate all cross-file references, including recipe alternatives and ingredient relationships.

The validator must collect all independently detectable errors across files instead of stopping at the first. Keep its JSON/TOML failure reports machine-readable, with nonzero exit status. Normal browsing commands may remain fail-fast.

## Git and scope

* Make atomic commits containing one coherent, working change with its tests and documentation, suitable for bisecting.
* For large requests, plan small, independently working increments and commit each as it is completed and checked. Do not wait until the whole request is finished and bundle all implementation into one large commit. Separate repository guidance, individual behaviors, and presentation changes where they can stand alone; include each increment's tests and documentation in its commit.
* Do not commit broken intermediate states. Separate unrelated data, library, CLI, and planning changes where practical.
* Preserve user changes; never reset or discard unrelated work.
* Do not push, publish, or add external services unless requested.
