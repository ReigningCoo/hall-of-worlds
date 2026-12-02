use shared::craft::Draft;
use shared::item::ItemKind;
use shared::item_form::RollRequest;
use shared::recipe::{Craft, RecipeBook};

use super::kinds;
use crate::craft_panel::{DraftWriter, draft_entries, write_ask};

#[test]
fn the_writer_offers_what_woodwork_makes() {
    let kinds = kinds();
    assert_eq!(kinds.first(), Some(&ItemKind::Bow));
    assert!(kinds.contains(&ItemKind::Cask));
    assert!(!kinds.contains(&ItemKind::Longsword));
}

#[test]
fn plans_are_woodwork_drafts() {
    let mut writer = DraftWriter::default();
    writer.kind = Some(ItemKind::Bow);
    assert!(write_ask(Craft::Woodwork, &writer).is_some());
    let mut book = RecipeBook::default();
    let draft = Draft::new(ItemKind::Bow, None, RollRequest::NONE);
    book.write_draft(Craft::Woodwork, draft, "Yew bow".to_owned());
    assert_eq!(draft_entries(&book, Craft::Woodwork).len(), 1);
    assert!(draft_entries(&book, Craft::Alchemy).is_empty());
}
