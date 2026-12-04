use shared::craft::Draft;
use shared::item::ItemKind;
use shared::item_form::RollRequest;
use shared::recipe::{Craft, RecipeBook};

use super::kinds;
use crate::craft_panel::{DraftWriter, draft_entries, write_ask};

#[test]
fn the_writer_offers_what_tailoring_makes() {
    let kinds = kinds();
    assert!(kinds.contains(&ItemKind::Tunic));
    assert!(kinds.contains(&ItemKind::Cloak));
    assert!(kinds.contains(&ItemKind::ArmingCap));
    assert!(!kinds.contains(&ItemKind::Longsword));
    assert!(!kinds.contains(&ItemKind::Strap));
}

#[test]
fn designs_are_tailoring_drafts() {
    assert!(Craft::Tailoring.takes_drafts());
    let mut writer = DraftWriter::default();
    writer.kind = Some(ItemKind::Cloak);
    assert!(write_ask(Craft::Tailoring, &writer).is_some());
    let mut book = RecipeBook::default();
    let draft = Draft::new(ItemKind::Cloak, None, RollRequest::NONE);
    book.write_draft(Craft::Tailoring, draft, "Plain cloak".to_owned());
    assert_eq!(draft_entries(&book, Craft::Tailoring).len(), 1);
    assert!(draft_entries(&book, Craft::Leatherwork).is_empty());
}
