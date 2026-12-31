//! Testable application state with cached visible rows and independent list filters.

use std::collections::HashSet;

use divebar::{Catalog, Ingredient, Inventory, Recipe};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::{
    Mode, SortOrder, browser_list::BrowserList, detail_view::DetailView,
    search_session::SearchSession,
};

/// Keyboard transition implementation.
mod input;

/// Detail links, navigation, and browser effects.
mod detail_navigation;

/// Ingredient shopping context and chooser transitions.
mod shopping;

/// Mouse list selection and detail activation.
mod mouse;

/// Viewport-sized paging and pointer-directed scrolling.
mod scroll;

/// Browser state independent of terminal ownership.
#[derive(Debug)]
pub struct App {
    /// Validated immutable recipe and ingredient data.
    pub(crate) catalog: Catalog,

    /// Optional supply list; discovery/configuration belongs to the CLI.
    pub(crate) inventory: Option<Inventory>,

    /// Shared semantic colors and terminal capability.
    pub(crate) theme: crate::Theme,

    /// Layout and focused-list mode.
    pub(crate) mode: Mode,

    /// Ingredient browsing state.
    pub(crate) ingredients: BrowserList,

    /// Global recipe browsing state, separate from drill-down searches.
    pub(crate) recipes: BrowserList,

    /// Ingredient-specific recipe browsing state.
    pub(crate) drill: BrowserList,

    /// Visible ingredient catalog indices.
    pub(crate) ingredient_rows: Vec<usize>,

    /// Visible global recipe catalog indices.
    pub(crate) recipe_rows: Vec<usize>,

    /// Visible recipe indices for the pinned ingredient.
    pub(crate) drill_rows: Vec<usize>,

    /// Per-ingredient recipe counts for the current inventory/category settings.
    pub(crate) use_counts: Vec<usize>,

    /// Whether category descendants count in ingredient drill-downs/use counts.
    pub(crate) include_subtypes: bool,

    /// Hide ingredients whose drink-use count is zero under the current matching settings.
    pub(crate) used_only: bool,

    /// Whether supplied inventory restricts visible records.
    pub(crate) available_only: bool,

    /// Live search rollback state, if editing.
    pub(crate) search: Option<SearchSession>,

    /// Full-screen recipe overlay, if open.
    pub(crate) modal: Option<DetailView>,

    /// Whether navigation keys target the side detail panel instead of the list.
    pub(crate) details_active: bool,

    /// Link cursor for the currently previewed list item.
    pub(crate) preview_cursor: crate::link_cursor::LinkCursor,

    /// Validated URL waiting for the event loop to invoke the platform browser.
    pub(crate) pending_url: Option<String>,

    /// Nonfatal browser failure shown in the header.
    pub(crate) notice: Option<String>,

    /// Last frame's web-link regions, consumed only by the terminal output layer.
    pub(crate) screen_links: Vec<crate::screen_link::ScreenLink>,

    /// Clickable regions from the last rendered frame.
    pub(crate) mouse_regions: Vec<crate::mouse_region::MouseRegion>,

    /// Scrollable pane geometry from the latest frame.
    pub(crate) scroll_regions: Vec<crate::scroll_region::ScrollRegion>,

    /// Topmost read-only help, independent of navigation and other modal state.
    pub(crate) help: Option<crate::help_modal::HelpModal>,

    /// Last frame showed resize guidance; only exit shortcuts are accepted until it fits.
    pub(crate) needs_resize: bool,

    /// Deliberate detail visits, independent of list selection and filters.
    pub(crate) history: crate::navigation_history::NavigationHistory,

    /// Unique deliberate visits, newest first; unaffected by history branch truncation.
    pub(crate) recent_items: Vec<crate::detail_target::DetailTarget>,

    /// Optional chooser over a frozen snapshot of recent visits.
    pub(crate) recent_modal: Option<crate::recent_modal::RecentModal>,

    /// Optional retailer/product link chooser, independent of navigation history.
    pub(crate) shopping: Option<crate::shopping_modal::ShoppingModal>,

    /// Side-panel detail offset.
    pub(crate) detail_scroll: u16,

    /// Largest valid side-panel offset for the last rendered viewport.
    pub(crate) detail_max_scroll: u16,

    /// Whether the event loop should stop.
    pub(crate) quit: bool,
}

impl App {
    /// Construct an ingredient-mode browser, initially hiding ingredients with no matching drinks.
    pub fn new(catalog: Catalog, inventory: Option<Inventory>, color: bool) -> Self {
        Self::with_theme(
            catalog,
            inventory,
            if color {
                crate::Theme::default()
            } else {
                crate::Theme::monochrome()
            },
        )
    }

    /// Construct a themed browser, initially hiding ingredients with no matching drinks.
    pub fn with_theme(catalog: Catalog, inventory: Option<Inventory>, theme: crate::Theme) -> Self {
        let available_only = inventory.is_some();

        let mut app = Self {
            catalog,
            inventory,
            theme,
            available_only,
            mode: Mode::Ingredients,
            ingredients: BrowserList::default(),
            recipes: BrowserList::default(),
            drill: BrowserList::default(),
            ingredient_rows: Vec::new(),
            recipe_rows: Vec::new(),
            drill_rows: Vec::new(),
            use_counts: Vec::new(),
            include_subtypes: false,
            used_only: true,
            search: None,
            modal: None,
            details_active: false,
            preview_cursor: Default::default(),
            pending_url: None,
            notice: None,
            screen_links: Vec::new(),
            mouse_regions: Vec::new(),
            scroll_regions: Vec::new(),
            help: None,
            needs_resize: false,
            history: Default::default(),
            recent_items: Vec::new(),
            recent_modal: None,
            shopping: None,
            detail_scroll: 0,
            detail_max_scroll: 0,
            quit: false,
        };

        app.refresh();

        app
    }

    /// Current browser mode, excluding an overlaid recipe modal.
    pub fn mode(&self) -> Mode {
        self.mode
    }

    /// Whether quit was requested.
    pub fn should_quit(&self) -> bool {
        self.quit
    }

    /// Whether the read-only keyboard-help overlay is open.
    pub fn is_help_open(&self) -> bool {
        self.help.is_some()
    }

    /// Whether a live search is being edited.
    pub fn is_searching(&self) -> bool {
        self.search.is_some()
    }

    /// Active list's fuzzy filter, whether committed or being edited.
    pub fn query(&self) -> &str {
        &self.active_browser().query
    }

    /// Active list's sort choice.
    pub fn sort_order(&self) -> SortOrder {
        self.active_browser().order()
    }

    /// Whether the active ordering is reversed.
    pub fn is_reversed(&self) -> bool {
        self.active_browser().reversed
    }

    /// Whether inventory availability currently restricts lists.
    pub fn available_only(&self) -> bool {
        self.available_only
    }

    /// Whether ingredient drill-downs and counts include category descendants.
    pub fn includes_subtypes(&self) -> bool {
        self.include_subtypes
    }

    /// Whether zero-use ingredients are hidden from ingredient browsing.
    ///
    /// Uses the displayed counts, including current inventory and category settings.
    /// This filter combines with fuzzy search and does not filter recipes directly.
    pub fn used_only(&self) -> bool {
        self.used_only
    }

    /// Borrow visible ingredients in current display order.
    pub fn visible_ingredients(&self) -> impl Iterator<Item = &Ingredient> {
        self.ingredient_rows
            .iter()
            .map(|&index| &self.catalog.ingredients()[index])
    }

    /// Borrow recipes in the currently focused recipe list; empty in ingredient mode.
    pub fn visible_recipes(&self) -> impl Iterator<Item = &Recipe> {
        self.active_recipe_rows()
            .iter()
            .map(|&index| &self.catalog.recipes()[index])
    }

    /// Currently selected ingredient, retained when its recipe list is focused.
    pub fn selected_ingredient(&self) -> Option<&Ingredient> {
        self.ingredients
            .state
            .selected()
            .and_then(|position| self.ingredient_rows.get(position))
            .map(|&index| &self.catalog.ingredients()[index])
    }

    /// Recipe selected in the focused list, if any.
    pub fn selected_recipe(&self) -> Option<&Recipe> {
        self.active_recipe_index()
            .map(|index| &self.catalog.recipes()[index])
    }

    /// Recipe pinned by the full-screen modal, if open.
    pub fn modal_recipe(&self) -> Option<&Recipe> {
        match self.modal.as_ref()?.target {
            crate::detail_target::DetailTarget::Recipe(index) => {
                Some(&self.catalog.recipes()[index])
            }
            _ => None,
        }
    }

    /// Ingredient opened by an internal detail link, independent of list filtering.
    pub fn modal_ingredient(&self) -> Option<&Ingredient> {
        match self.modal.as_ref()?.target {
            crate::detail_target::DetailTarget::Ingredient(index) => {
                Some(&self.catalog.ingredients()[index])
            }
            _ => None,
        }
    }

    /// Whether the centered recent-items chooser overlays the current screen.
    pub fn is_recent_open(&self) -> bool {
        self.recent_modal.is_some()
    }

    /// Unique deliberately visited catalog items, newest first, for this session.
    ///
    /// List selection and web-source activation do not add recent entries.
    pub fn recent_items(&self) -> impl Iterator<Item = crate::LinkTarget> + '_ {
        self.recent_items.iter().map(|target| match *target {
            crate::detail_target::DetailTarget::Ingredient(index) => {
                crate::LinkTarget::Ingredient(self.catalog.ingredients()[index].id.clone())
            }
            crate::detail_target::DetailTarget::Recipe(index) => {
                crate::LinkTarget::Recipe(self.catalog.recipes()[index].id.clone())
            }
        })
    }

    /// Current detail/modal scroll offset.
    pub fn scroll_offset(&self) -> u16 {
        self.modal
            .as_ref()
            .map_or(self.detail_scroll, |modal| modal.scroll)
    }

    /// Largest current detail/modal scroll offset, updated when rendering.
    pub fn max_scroll_offset(&self) -> u16 {
        self.modal
            .as_ref()
            .map_or(self.detail_max_scroll, |modal| modal.max_scroll)
    }

    /// Resolve the list currently accepting navigation/query/sort keys.
    pub(crate) fn active_browser(&self) -> &BrowserList {
        match self.mode {
            Mode::Ingredients => &self.ingredients,
            Mode::IngredientRecipes => &self.drill,
            Mode::Recipes => &self.recipes,
        }
    }

    /// Mutably resolve the focused browser without touching the other modes' state.
    pub(crate) fn active_browser_mut(&mut self) -> &mut BrowserList {
        match self.mode {
            Mode::Ingredients => &mut self.ingredients,
            Mode::IngredientRecipes => &mut self.drill,
            Mode::Recipes => &mut self.recipes,
        }
    }

    /// Resolve the displayed recipe index list for the current mode.
    pub(crate) fn active_recipe_rows(&self) -> &[usize] {
        match self.mode {
            Mode::Ingredients => &[],
            Mode::IngredientRecipes => &self.drill_rows,
            Mode::Recipes => &self.recipe_rows,
        }
    }

    /// Resolve the selected recipe's catalog index, rather than its visible row.
    pub(crate) fn active_recipe_index(&self) -> Option<usize> {
        self.active_browser()
            .state
            .selected()
            .and_then(|position| self.active_recipe_rows().get(position))
            .copied()
    }

    /// Resolve the selected item's catalog index for search cancellation.
    pub(crate) fn active_item(&self) -> Option<usize> {
        match self.mode {
            Mode::Ingredients => self
                .ingredients
                .state
                .selected()
                .and_then(|position| self.ingredient_rows.get(position))
                .copied(),
            _ => self.active_recipe_index(),
        }
    }

    /// Borrow the supply list only when filtering is enabled.
    pub(crate) fn effective_inventory(&self) -> Option<&Inventory> {
        self.inventory.as_ref().filter(|_| self.available_only)
    }

    /// Rebuild filtered rows/counts while preserving selections by catalog index.
    pub(crate) fn refresh(&mut self) {
        let old_ingredient = self
            .ingredients
            .state
            .selected()
            .and_then(|position| self.ingredient_rows.get(position))
            .copied();
        let old_recipe = self
            .recipes
            .state
            .selected()
            .and_then(|position| self.recipe_rows.get(position))
            .copied();
        let old_drill = self
            .drill
            .state
            .selected()
            .and_then(|position| self.drill_rows.get(position))
            .copied();

        self.use_counts = (0..self.catalog.ingredients().len())
            .map(|index| {
                let id = &self.catalog.ingredients()[index].id;

                if self.include_subtypes {
                    self.catalog
                        .recipes_in_category(id)
                        .iter()
                        .filter(|recipe| {
                            self.effective_inventory()
                                .is_none_or(|i| i.can_make(recipe))
                        })
                        .count()
                } else {
                    self.catalog
                        .ingredient_recipe_count(id, self.effective_inventory())
                }
            })
            .collect();

        let matched: Option<HashSet<_>> = (!self.ingredients.query.is_empty()).then(|| {
            self.catalog
                .fuzzy_ingredients(&self.ingredients.query, self.catalog.ingredients().len())
                .into_iter()
                .map(|ingredient| ingredient.id.as_str())
                .collect()
        });

        let mut ingredient_rows: Vec<_> = self
            .catalog
            .ingredients()
            .iter()
            .enumerate()
            .filter(|(_, ingredient)| {
                matched
                    .as_ref()
                    .is_none_or(|ids| ids.contains(ingredient.id.as_str()))
            })
            .filter(|(_, ingredient)| {
                self.effective_inventory()
                    .is_none_or(|i| i.has_ingredient(&ingredient.id))
            })
            .filter(|(index, _)| !self.used_only || self.use_counts[*index] > 0)
            .map(|(index, _)| index)
            .collect();

        ingredient_rows.sort_by(|&left, &right| {
            let names = name_key(&self.catalog.ingredients()[left].name)
                .cmp(&name_key(&self.catalog.ingredients()[right].name));

            if self.ingredients.order() == SortOrder::Count {
                self.use_counts[right]
                    .cmp(&self.use_counts[left])
                    .then(names)
            } else {
                names
            }
        });

        if self.ingredients.reversed {
            ingredient_rows.reverse();
        }

        self.ingredients.restore(&ingredient_rows, old_ingredient);
        self.ingredient_rows = ingredient_rows;
        self.recipe_rows = self.recipe_candidates(&self.recipes, None);
        self.recipes.restore(&self.recipe_rows, old_recipe);

        let allowed: HashSet<_> = self
            .selected_ingredient()
            .map(|ingredient| {
                if self.include_subtypes {
                    self.catalog.recipes_in_category(&ingredient.id)
                } else {
                    self.catalog.recipes_by_ingredient(&ingredient.id).collect()
                }
            })
            .unwrap_or_default()
            .into_iter()
            .map(|recipe| recipe.id.as_str())
            .collect();

        self.drill_rows = self.recipe_candidates(&self.drill, Some(&allowed));
        self.drill.restore(&self.drill_rows, old_drill);

        if self.mode == Mode::IngredientRecipes && self.selected_ingredient().is_none() {
            self.mode = Mode::Ingredients;
        }
    }

    /// Filter and sort a recipe list within an optional ingredient-specific scope.
    fn recipe_candidates(
        &self,
        browser: &BrowserList,
        allowed: Option<&HashSet<&str>>,
    ) -> Vec<usize> {
        let matched: Option<HashSet<_>> = (!browser.query.is_empty()).then(|| {
            self.catalog
                .fuzzy_recipes(&browser.query, self.catalog.recipes().len())
                .into_iter()
                .map(|recipe| recipe.id.as_str())
                .collect()
        });

        let mut rows: Vec<_> = self
            .catalog
            .recipes()
            .iter()
            .enumerate()
            .filter(|(_, recipe)| allowed.is_none_or(|ids| ids.contains(recipe.id.as_str())))
            .filter(|(_, recipe)| {
                matched
                    .as_ref()
                    .is_none_or(|ids| ids.contains(recipe.id.as_str()))
            })
            .filter(|(_, recipe)| {
                self.effective_inventory()
                    .is_none_or(|i| i.can_make(recipe))
            })
            .map(|(index, _)| index)
            .collect();

        rows.sort_by(|&left, &right| {
            let left = &self.catalog.recipes()[left];
            let right = &self.catalog.recipes()[right];
            let names = name_key(&left.name).cmp(&name_key(&right.name));

            if browser.order() == SortOrder::Count {
                right
                    .ingredients
                    .len()
                    .cmp(&left.ingredients.len())
                    .then(names)
            } else {
                names
            }
        });

        if browser.reversed {
            rows.reverse();
        }

        rows
    }
}

/// Normalize display names for stable, case/accent-insensitive alphabetical sorting.
pub(crate) fn name_key(name: &str) -> String {
    name.to_lowercase()
        .nfkd()
        .filter(|character| !is_combining_mark(*character))
        .collect()
}
