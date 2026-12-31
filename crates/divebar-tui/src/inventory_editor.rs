//! Explicit inventory checkbox state, filtering, filename editing, and safe saving.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use divebar::{Catalog, CatalogError, Ingredient, Inventory, InventoryDraft, StockState};

use crate::{
    App, InventoryPhase, InventoryView, Theme, browser_list::BrowserList,
    search_session::SearchSession,
};

/// Keyboard-testable inventory generation/editing, separate from recipe browsing.
#[derive(Debug)]
pub struct InventoryEditor {
    /// Immutable definitions; availability never filters this list.
    pub(crate) catalog: Catalog,

    /// Active/partial IDs and ordinary comment notes.
    pub(crate) draft: InventoryDraft,

    /// Current stock/group view, combined with the fuzzy filter.
    pub(crate) view: InventoryView,

    /// Catalog indices admitted when the view was last applied; stock changes do not evict rows.
    pub(crate) view_members: HashSet<usize>,

    /// Highlighted choice in the view modal.
    pub(crate) view_cursor: usize,

    /// Shared ingredient detail, shopping, URL, and mouse interaction state.
    pub(crate) detail: App,

    /// Clickable checkbox rows from the latest frame.
    pub(crate) mouse_rows: Vec<(ratatui::layout::Rect, usize)>,

    /// Modal actions from the latest frame, isolated from underlying list hits.
    pub(crate) mouse_keys: Vec<(ratatui::layout::Rect, crossterm::event::KeyCode)>,

    /// Last rendered checkbox panel, excluding no layout assumptions about terminal size.
    pub(crate) list_area: ratatui::layout::Rect,

    /// Last rendered view-chooser content area.
    pub(crate) view_area: ratatui::layout::Rect,

    /// First visible option in a short view chooser.
    pub(crate) view_offset: usize,

    /// Read-only inventory controls displayed above any current editor dialog.
    pub(crate) help: Option<crate::help_modal::HelpModal>,

    /// Last frame showed resize guidance, suspending draft and modal edits.
    pub(crate) needs_resize: bool,

    /// Current checkbox-list query, selection, and viewport.
    pub(crate) browser: BrowserList,

    /// Visible catalog indices, sorted by display name.
    pub(crate) rows: Vec<usize>,

    /// Output path, resolved against cwd only when used by the filesystem.
    pub(crate) path: PathBuf,

    /// Current interaction state.
    pub(crate) phase: InventoryPhase,

    /// Search rollback state while editing a query.
    pub(crate) search: Option<SearchSession>,

    /// Live filename input, separate until accepted.
    pub(crate) filename: String,

    /// Whether accepting a rename returns to save confirmation.
    pub(crate) rename_from_save: bool,

    /// Nonfatal filename/save error shown without losing the draft.
    pub(crate) notice: Option<String>,

    /// Saved path on success, or none when discarded/interrupted.
    pub(crate) saved: Option<PathBuf>,
}

/// Keyboard transitions and explicitly confirmed filesystem effects.
mod input;

/// Themed rendering, hit testing, and contextual key legends.
mod ui;

impl InventoryEditor {
    /// Start with all ingredients visible and optionally seed exact existing inventory IDs.
    ///
    /// Implied parent categories are not checked. Nothing is written before confirmation.
    ///
    /// # Errors
    ///
    /// Rejects blank/control-containing filenames or initial IDs absent from this catalog.
    pub fn new(
        catalog: Catalog,
        path: impl Into<PathBuf>,
        initial: Option<&Inventory>,
    ) -> Result<Self, CatalogError> {
        Self::with_theme(
            catalog,
            path,
            initial
                .map(InventoryDraft::from_inventory)
                .unwrap_or_default(),
            Theme::default(),
        )
    }

    /// Start from an editable draft with an explicit shared theme.
    ///
    /// # Errors
    ///
    /// Rejects invalid filenames or tracked IDs absent from this catalog.
    pub fn with_theme(
        catalog: Catalog,
        path: impl Into<PathBuf>,
        draft: InventoryDraft,
        theme: Theme,
    ) -> Result<Self, CatalogError> {
        let path = path.into();
        if !valid_path(&path) {
            return Err(CatalogError::InvalidData(
                "inventory filename must name a file and contain no control characters".into(),
            ));
        }
        Inventory::from_ids(draft.tracked_ids(), &catalog)?;
        let detail = App::with_theme(catalog.clone(), None, theme);
        let view_members = (0..catalog.ingredients().len()).collect();

        let mut editor = Self {
            catalog,
            draft,
            view: InventoryView::All,
            view_members,
            view_cursor: 0,
            detail,
            mouse_rows: Vec::new(),
            mouse_keys: Vec::new(),
            list_area: Default::default(),
            view_area: Default::default(),
            view_offset: 0,
            help: None,
            needs_resize: false,
            path,
            browser: BrowserList::default(),
            rows: Vec::new(),
            phase: InventoryPhase::Browse,
            search: None,
            filename: String::new(),
            rename_from_save: false,
            notice: None,
            saved: None,
        };
        editor.refresh();
        Ok(editor)
    }

    /// Current interaction state.
    pub fn phase(&self) -> InventoryPhase {
        self.phase
    }

    /// Output path; renaming never changes checked IDs.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Active live/committed fuzzy query.
    pub fn query(&self) -> &str {
        &self.browser.query
    }

    /// Filename being typed in the rename modal.
    pub fn filename_input(&self) -> &str {
        &self.filename
    }

    /// Last nonfatal save/input error.
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    /// Number checked, including filtered-out selections.
    pub fn selected_count(&self) -> usize {
        self.draft.active_ids().count()
    }

    /// Whether this exact canonical ID is checked; implied parent stock is not checked.
    pub fn is_checked(&self, id: &str) -> bool {
        self.stock_state(id) == StockState::InStock
    }

    /// Exact checked IDs in canonical sorted order.
    pub fn selected_ids(&self) -> impl Iterator<Item = &str> {
        self.draft.active_ids()
    }

    /// Exact stock state; ancestors and substitutions never imply a checked box.
    pub fn stock_state(&self, id: &str) -> StockState {
        self.draft.state(id)
    }

    /// Current stock/group visibility filter.
    pub fn view(&self) -> InventoryView {
        self.view
    }

    /// Apply a fresh view snapshot without losing stock, query, or filename.
    ///
    /// Stock edits leave membership fixed until this method is called again,
    /// including when the same view is reapplied. Fuzzy search only narrows the snapshot.
    pub fn set_view(&mut self, view: InventoryView) {
        self.view = view;
        self.view_members = self
            .catalog
            .ingredients()
            .iter()
            .enumerate()
            .filter(|(_, ingredient)| view.includes(ingredient, self.draft.state(&ingredient.id)))
            .map(|(index, _)| index)
            .collect();
        self.refresh();
    }

    /// Whether a shared ingredient detail/shopping overlay is open.
    pub fn is_info_open(&self) -> bool {
        self.detail.modal.is_some() || self.detail.is_shopping_open()
    }

    /// Whether the inventory keyboard-help overlay is open.
    pub fn is_help_open(&self) -> bool {
        self.help.is_some()
    }

    /// Visible records in name order, not fuzzy relevance order.
    pub fn visible_ingredients(&self) -> impl Iterator<Item = &Ingredient> {
        self.rows
            .iter()
            .map(|&index| &self.catalog.ingredients()[index])
    }

    /// Ingredient currently under the cursor.
    pub fn current_ingredient(&self) -> Option<&Ingredient> {
        self.current_index()
            .map(|index| &self.catalog.ingredients()[index])
    }

    /// Whether saving, discarding, or interruption has completed.
    pub fn should_quit(&self) -> bool {
        self.phase == InventoryPhase::Finished
    }

    /// Successfully written path, absent on discard/interruption or before completion.
    pub fn saved_path(&self) -> Option<&Path> {
        self.saved.as_deref()
    }

    /// Resolve the visible cursor to a stable catalog index.
    pub(crate) fn current_index(&self) -> Option<usize> {
        self.browser
            .state
            .selected()
            .and_then(|row| self.rows.get(row))
            .copied()
    }

    /// Rebuild visible rows, retaining checked IDs and the selected identity.
    pub(crate) fn refresh(&mut self) {
        let previous = self.current_index();
        let matched: Option<HashSet<_>> = (!self.browser.query.is_empty()).then(|| {
            self.catalog
                .fuzzy_ingredients(&self.browser.query, self.catalog.ingredients().len())
                .iter()
                .map(|ingredient| ingredient.id.as_str())
                .collect()
        });
        let mut rows: Vec<_> = self
            .catalog
            .ingredients()
            .iter()
            .enumerate()
            .filter(|(index, ingredient)| {
                self.view_members.contains(index)
                    && matched
                        .as_ref()
                        .is_none_or(|ids| ids.contains(ingredient.id.as_str()))
            })
            .map(|(index, _)| index)
            .collect();
        rows.sort_by(|&left, &right| {
            crate::app::name_key(&self.catalog.ingredients()[left].name)
                .cmp(&crate::app::name_key(
                    &self.catalog.ingredients()[right].name,
                ))
                .then_with(|| {
                    self.catalog.ingredients()[left]
                        .id
                        .cmp(&self.catalog.ingredients()[right].id)
                })
        });
        self.browser.restore(&rows, previous);
        self.rows = rows;
    }
}

/// Require a usable filename while preserving literal relative paths and Unicode.
fn valid_path(path: &Path) -> bool {
    path.file_name().is_some()
        && !path.as_os_str().is_empty()
        && !path.to_string_lossy().trim().is_empty()
        && !path.to_string_lossy().chars().any(char::is_control)
}
