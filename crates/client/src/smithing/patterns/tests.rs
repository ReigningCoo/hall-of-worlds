use shared::craft::Draft;
use shared::item::ItemKind;
use shared::item_form::RollRequest;
use shared::recipe::{Craft, RecipeBook};

use super::kinds;
use crate::craft_panel::{DraftWriter, draft_entries, write_ask};

#[test]
fn the_writer_offers_what_smithing_makes() {
    let kinds = kinds();
    assert!(kinds.contains(&ItemKind::Longsword));
    assert!(kinds.contains(&ItemKind::TorsoArmour));
    assert!(!kinds.contains(&ItemKind::Bow));
    assert!(!kinds.contains(&ItemKind::Cask));
}

#[test]
fn patterns_are_smithing_drafts() {
    let mut writer = DraftWriter::default();
    writer.kind = Some(ItemKind::Longsword);
    assert!(write_ask(Craft::Smithing, &writer).is_some());
    let mut book = RecipeBook::default();
    let draft = Draft::new(ItemKind::Longsword, None, RollRequest::NONE);
    book.write_draft(Craft::Smithing, draft, "Iron longsword".to_owned());
    assert_eq!(draft_entries(&book, Craft::Smithing).len(), 1);
    assert!(draft_entries(&book, Craft::Woodwork).is_empty());
}
