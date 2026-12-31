# Screenshot captures

These PNGs are exported from **real Ratatui frames**, using the same renderer and
key transitions as the terminal app. They are not interface mockups or generated
artwork. The inventory capture uses a synthetic draft and never reads or writes
the user's `Inventory.txt`. Tokyo Night is rendered at 144 × 34 terminal cells;
the resize-guidance example uses a deliberately undersized 72 × 18 window.

Regenerate from the workspace root:

```sh
cargo run -p divebar-tui --example screenshots
```

This writes intermediate SVGs here (ignored by Git). Rasterize using
ImageMagick and a monospace font. On macOS:

```sh
magick -font /System/Library/Fonts/Menlo.ttc docs/screenshots/browser.svg docs/screenshots/browser.png
magick -font /System/Library/Fonts/Menlo.ttc docs/screenshots/recipe.svg docs/screenshots/recipe.png
magick -font /System/Library/Fonts/Menlo.ttc docs/screenshots/help.svg docs/screenshots/help.png
magick -font /System/Library/Fonts/Menlo.ttc docs/screenshots/resize.svg docs/screenshots/resize.png
magick -font /System/Library/Fonts/Menlo.ttc docs/screenshots/inventory.svg docs/screenshots/inventory.png
```

On other systems, supply the path to an installed monospace font instead.
Terminal fonts and glyph rendering vary, but captured text, layout, highlighting,
and colors come directly from the application.
