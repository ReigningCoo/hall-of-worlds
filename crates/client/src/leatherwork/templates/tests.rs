use shared::craft::Draft;
use shared::item::ItemKind;
use shared::item_form::RollRequest;
use shared::recipe::{Craft, RecipeBook};

use super::kinds;
use crate::craft_panel::{DraftWriter, draft_entries, write_ask};

#[test]
fn the_writer_offers_what_leatherwork_makes() {
    let kinds = kinds();
    assert!(kinds.contains(&ItemKind::Boots));
    assert!(kinds.contains(&ItemKind::Belt));
    assert!(kinds.contains(&ItemKind::Strap));
    assert!(kinds.contains(&ItemKind::LeatherCord));
    assert!(!kinds.contains(&ItemKind::Longsword));
    assert!(!kinds.contains(&ItemKind::Cask));
}

#[test]
fn templates_are_leatherwork_drafts() {
    let mut writer = DraftWriter::default();
    writer.kind = Some(ItemKind::Belt);
    assert!(write_ask(Craft::Leatherwork, &writer).is_some());
    let mut book = RecipeBook::default();
    let draft = Draft::new(ItemKind::Belt, None, RollRequest::NONE);
    book.write_draft(Craft::Leatherwork, draft, "Plain belt".to_owned());
    assert_eq!(draft_entries(&book, Craft::Leatherwork).len(), 1);
    assert!(draft_entries(&book, Craft::Smithing).is_empty());
}
