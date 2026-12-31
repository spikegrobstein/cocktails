//! Structured keyboard-help sections, with shortcuts separate from their descriptions.

/// One keyboard reference section rendered using shared key/action columns.
#[derive(Debug, Clone, Copy)]
pub(crate) struct HelpSection {
    /// Section heading spanning both columns.
    pub(crate) title: &'static str,

    /// Shortcut labels and descriptions; empty labels introduce explanatory notes.
    pub(crate) bindings: &'static [(&'static str, &'static str)],
}

/// Shared detail, store-link, chooser, and history controls.
const DETAILS: HelpSection = HelpSection {
    title: "Details, stores, and history",
    bindings: &[
        (
            "Tab / Shift+Tab",
            "Focus links and cycle forward / backward",
        ),
        ("↑ / ↓ or k / j", "Cycle links while in details"),
        ("Enter", "Follow the selected link"),
        ("Esc", "Close details or return focus to the list"),
        ("PgUp / PgDn", "Scroll one visible screen of details"),
        (
            "Home / End",
            "Jump to the beginning / end of full-screen details",
        ),
        (
            "^",
            "Open store links for the current or focused ingredient",
        ),
        (
            "↑ / ↓ / Tab",
            "Choose an entry in a store or recently viewed chooser",
        ),
        ("Enter / → / l", "Open the selected chooser entry"),
        ("Esc / ← / h", "Close the chooser"),
        ("PgUp / PgDn", "Move one screen in a chooser"),
        (
            "Shift+[ / Shift+]",
            "Back / forward through deliberate visits ({ / } also work)",
        ),
        (
            "Shift+H",
            "Open / close recently viewed items; plain h remains Left",
        ),
    ],
};

/// Shared help navigation; no pointer instructions are displayed.
const HELP: HelpSection = HelpSection {
    title: "Help",
    bindings: &[
        (
            "?",
            "Open help outside text entry; literal text in search or filename input",
        ),
        ("↑ / ↓ or k / j", "Scroll help one line"),
        ("PgUp / PgDn", "Scroll help one visible screen"),
        ("Home / End", "Jump to the beginning / end of help"),
        (
            "Esc / ? / Enter / q",
            "Close help without changing the underlying view",
        ),
    ],
};

/// Complete browser keyboard reference, including shortcuts omitted from the footer.
pub(crate) const BROWSER: &[HelpSection] = &[
    HelpSection {
        title: "Tabs and selection",
        bindings: &[
            ("1 / i", "Ingredients tab"),
            ("2 / b", "Recipes tab"),
            ("↑ / ↓ or k / j", "Select an item"),
            ("Home / End", "Select the first / last item"),
            ("PgUp / PgDn", "Move one visible screen of items"),
            (
                "Enter / r / → / l",
                "Browse recipes for the selected ingredient",
            ),
            ("Enter", "Open full-screen details for the selected recipe"),
            (
                "Esc / ← / h",
                "Return to ingredients from the recipe drill-down",
            ),
        ],
    },
    HelpSection {
        title: "Search, sorting, and filters",
        bindings: &[
            ("/", "Edit a live fuzzy query"),
            (
                "Enter / Esc",
                "Apply / cancel search and restore the previous query",
            ),
            ("Ctrl+u", "Clear the query while typing"),
            (
                "Ctrl+j / Ctrl+k",
                "Select next / previous while typing; arrows also work",
            ),
            ("Esc", "Clear the current query while browsing a list"),
            ("s", "Cycle sorting"),
            ("S", "Reverse the current order"),
            (
                "f",
                "Hide / show ingredients with zero matching drinks; hidden by default",
            ),
            (
                "c",
                "Include / exclude category descendants in drink counts and matches",
            ),
            (
                "a",
                "Toggle availability filtering when an inventory is loaded",
            ),
            (
                "",
                "The f filter uses the current availability and category settings.",
            ),
        ],
    },
    DETAILS,
    HELP,
    HelpSection {
        title: "Exit",
        bindings: &[
            (
                "q",
                "Quit the browser outside text entry; close help while it is open",
            ),
            (
                "Ctrl+c",
                "Quit immediately, including during search or help",
            ),
        ],
    },
];

/// Inventory-specific keyboard reference with the shared detail/help controls.
pub(crate) const INVENTORY: &[HelpSection] = &[
    HelpSection {
        title: "Inventory selection",
        bindings: &[
            ("↑ / ↓ or k / j", "Move between ingredients"),
            ("Home / End", "Select the first / last ingredient"),
            ("PgUp / PgDn", "Move one visible screen of ingredients"),
            (
                "Space / Enter",
                "Toggle checked / unchecked; partial becomes checked",
            ),
            ("-", "Toggle partial / unchecked; checked becomes partial"),
            (
                "f",
                "Choose All, In stock, Not in stock, Partial, Booze, or Extras",
            ),
            (
                "",
                "View membership stays fixed until you apply a view again.",
            ),
            (
                "",
                "Partial items save as # ingredient-id and do not count as available stock.",
            ),
        ],
    },
    HelpSection {
        title: "Search and ingredient information",
        bindings: &[
            ("/", "Edit a live fuzzy query"),
            (
                "Enter / Esc",
                "Apply / cancel search and restore the previous query",
            ),
            ("Ctrl+u", "Clear the query while typing"),
            (
                "Ctrl+j / Ctrl+k",
                "Select next / previous while typing; arrows also work",
            ),
            ("i", "Open ingredient information"),
            ("^", "Open the ingredient's product / store-search links"),
        ],
    },
    HelpSection {
        title: "Filename and saving",
        bindings: &[
            ("r", "Change the output filename"),
            ("Enter / Esc", "Accept / cancel filename entry"),
            ("Ctrl+u", "Clear the filename while typing"),
            ("Esc / q", "Offer save, discard, rename, or keep editing"),
            ("Enter / s / y", "Save from the save prompt"),
            ("n / d", "Discard and quit from the save prompt"),
            ("r", "Rename from either save or replacement prompt"),
            ("Esc / q", "Return to editing from the save prompt"),
            ("y", "Confirm replacement of an existing file"),
            ("Enter / n / Esc / q", "Cancel the replacement prompt"),
            (
                "",
                "Renaming changes the destination, not the inventory draft.",
            ),
        ],
    },
    DETAILS,
    HELP,
    HelpSection {
        title: "Exit",
        bindings: &[("Ctrl+c", "Quit without saving, including from help")],
    },
];
