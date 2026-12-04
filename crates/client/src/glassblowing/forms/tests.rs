use shared::craft::Draft;
use shared::item::ItemKind;
use shared::item_form::RollRequest;
use shared::recipe::{Craft, RecipeBook};

use super::kinds;
use crate::craft_panel::{DraftWriter, draft_entries, write_ask};

#[test]
fn the_writer_offers_what_glass_makes() {
    let kinds = kinds();
    assert!(kinds.contains(&ItemKind::Bottle));
    assert!(kinds.contains(&ItemKind::Vessel));
    assert!(kinds.contains(&ItemKind::Retort));
    assert!(kinds.contains(&ItemKind::Pelican));
    assert!(!kinds.contains(&ItemKind::Longsword));
    assert!(!kinds.contains(&ItemKind::Cask));
}

#[test]
fn forms_are_glassblowing_drafts() {
    let mut writer = DraftWriter::default();
    writer.kind = Some(ItemKind::Bottle);
    assert!(write_ask(Craft::Glassblowing, &writer).is_some());
    let mut book = RecipeBook::default();
    let draft = Draft::new(ItemKind::Bottle, None, RollRequest::NONE);
    book.write_draft(Craft::Glassblowing, draft, "Plain bottle".to_owned());
    assert_eq!(draft_entries(&book, Craft::Glassblowing).len(), 1);
    assert!(draft_entries(&book, Craft::Pottery).is_empty());
}
