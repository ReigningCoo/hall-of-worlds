use shared::craft::Draft;
use shared::item::ItemKind;
use shared::item_form::RollRequest;
use shared::recipe::{Craft, RecipeBook};

use super::kinds;
use crate::craft_panel::{DraftWriter, draft_entries, write_ask};

#[test]
fn the_writer_offers_rings_and_necklaces() {
    assert_eq!(kinds(), vec![ItemKind::Ring, ItemKind::Necklace]);
}

#[test]
fn designs_are_jewellery_drafts() {
    assert!(Craft::Jewellery.takes_drafts());
    let mut writer = DraftWriter::default();
    writer.kind = Some(ItemKind::Ring);
    assert!(write_ask(Craft::Jewellery, &writer).is_some());
    let mut book = RecipeBook::default();
    let draft = Draft::new(ItemKind::Necklace, None, RollRequest::NONE);
    book.write_draft(Craft::Jewellery, draft, "Gold chain".to_owned());
    assert_eq!(draft_entries(&book, Craft::Jewellery).len(), 1);
    assert!(draft_entries(&book, Craft::Tailoring).is_empty());
}
