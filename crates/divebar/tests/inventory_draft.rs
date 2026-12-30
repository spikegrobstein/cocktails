//! Partial inventory states and preserved ordinary comments.

use divebar::{Catalog, Inventory, InventoryDraft, InventoryGroup, StockState};

/// Two ingredients with deliberately independent display groups.
fn catalog() -> Catalog {
    Catalog::new(
        vec![
            toml::from_str("id='gin'\nname='Gin'\ninventory_group='booze'").unwrap(),
            toml::from_str("id='mint'\nname='Mint'").unwrap(),
        ],
        vec![],
    )
    .unwrap()
}

/// Partial entries remain comments for availability but round-trip as editor state.
#[test]
fn partial_stock_and_comment_round_trip() {
    let catalog = catalog();
    let text = "# My bar notes\n# gin\nmint\n# unknown-is-a-note\n";
    let draft = InventoryDraft::from_text(text, &catalog).unwrap();
    assert_eq!(draft.state("gin"), StockState::Partial);
    assert_eq!(draft.state("mint"), StockState::InStock);
    let written = draft.to_text();
    assert!(written.starts_with("# My bar notes\n# unknown-is-a-note\n"));
    assert!(written.contains("# gin\nmint\n"));
    let inventory = Inventory::from_text(&written, &catalog).unwrap();
    assert!(!inventory.has_ingredient("gin"));
    assert!(inventory.has_ingredient("mint"));
    assert_eq!(
        InventoryDraft::from_text(&written, &catalog)
            .unwrap()
            .to_text(),
        written
    );
    assert_eq!(
        InventoryDraft::from_text("#gin\ngin\n# gin", &catalog)
            .unwrap()
            .state("gin"),
        StockState::InStock
    );
}

/// State changes are exclusive and reject unknown/alias identifiers.
#[test]
fn change_stock_states() {
    let catalog = catalog();
    let mut draft = InventoryDraft::default();
    for state in [
        StockState::Partial,
        StockState::InStock,
        StockState::NotInStock,
    ] {
        draft.set("gin", state, &catalog).unwrap();
        assert_eq!(draft.state("gin"), state);
    }
    assert!(draft.to_text().is_empty());
    assert!(draft.set("Gin", StockState::InStock, &catalog).is_err());
    assert!(InventoryDraft::from_text("unknown\n", &catalog).is_err());
    assert_eq!(
        InventoryDraft::from_text("# unknown\n", &catalog)
            .unwrap()
            .to_text(),
        "# unknown\n"
    );
}

/// Draft writing shares no-clobber behavior and carries comments through file reloads.
#[test]
fn draft_file_round_trip() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("Inventory.txt");
    let catalog = catalog();
    let draft = InventoryDraft::from_text("# note\n#gin\nmint\n", &catalog).unwrap();
    draft.write_file(&path, false).unwrap();
    assert!(draft.write_file(&path, false).is_err());
    let loaded = InventoryDraft::from_file(&path, &catalog).unwrap();
    assert_eq!(loaded.to_text(), draft.to_text());
    assert_eq!(loaded.active_ids().collect::<Vec<_>>(), ["mint"]);
    assert_eq!(loaded.partial_ids().collect::<Vec<_>>(), ["gin"]);
    assert!(InventoryDraft::from_file(directory.path().join("missing"), &catalog).is_err());
}

/// Display groups are explicit, serialized metadata, not inferred stock or store-search flags.
#[test]
fn inventory_groups_are_independent_metadata() {
    let catalog = catalog();
    assert_eq!(
        catalog.ingredients()[0].inventory_group,
        InventoryGroup::Booze
    );
    assert_eq!(
        catalog.ingredients()[1].inventory_group,
        InventoryGroup::Extra
    );
    assert!(!catalog.ingredients()[0].store_search);
    let text = toml::to_string(&catalog.ingredients()[0]).unwrap();
    assert!(text.contains("inventory_group = \"booze\""));
    let text = toml::to_string(&catalog.ingredients()[1]).unwrap();
    assert!(!text.contains("inventory_group"));
    assert!(
        toml::from_str::<divebar::Ingredient>("id='x'\nname='X'\ninventory_group='unknown'")
            .is_err()
    );
}

/// Checked-in group choices distinguish bar alcohol from produce/preparations.
#[test]
fn repository_inventory_groups() {
    let catalog =
        Catalog::from_directory(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
            .unwrap();
    for (id, expected) in [
        ("gin", InventoryGroup::Booze),
        ("campari", InventoryGroup::Booze),
        ("lillet-blanc", InventoryGroup::Booze),
        ("mint", InventoryGroup::Extra),
        ("salt", InventoryGroup::Extra),
        ("lemon", InventoryGroup::Extra),
        ("simple-syrup", InventoryGroup::Extra),
    ] {
        assert_eq!(
            catalog
                .ingredients()
                .iter()
                .find(|i| i.id == id)
                .unwrap()
                .inventory_group,
            expected
        );
    }
}
