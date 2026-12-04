use shared::craft::Draft;
use shared::item::ItemKind;
use shared::item_form::RollRequest;
use shared::material::Material;
use shared::recipe::{Craft, RecipeBook};
use shared::vessel::VesselKind;

use super::{Forms, kinds};
use crate::craft_panel::{DraftWriter, OptionValue, draft_entries, write_ask};

#[test]
fn the_writer_offers_what_clay_makes() {
    let kinds = kinds();
    assert!(kinds.contains(&ItemKind::Vessel));
    assert!(kinds.contains(&ItemKind::Bowl));
    assert!(kinds.contains(&ItemKind::Cupel));
    assert!(kinds.contains(&ItemKind::SmithsCrucible));
    assert!(!kinds.contains(&ItemKind::Longsword));
    assert!(!kinds.contains(&ItemKind::Cask));
}

#[test]
fn the_writer_keeps_to_clay() {
    let only = Forms::default().writer.only;
    assert!(only.contains(&OptionValue::Material(Material::Stoneware)));
    assert!(only.contains(&OptionValue::Vessel(VesselKind::Jug)));
    assert!(!only.contains(&OptionValue::Material(Material::Glass)));
    assert!(!only.contains(&OptionValue::Vessel(VesselKind::Goblet)));
}

#[test]
fn forms_are_pottery_drafts() {
    let mut writer = DraftWriter::default();
    writer.kind = Some(ItemKind::Bowl);
    assert!(write_ask(Craft::Pottery, &writer).is_some());
    let mut book = RecipeBook::default();
    let draft = Draft::new(ItemKind::Bowl, None, RollRequest::NONE);
    book.write_draft(Craft::Pottery, draft, "Plain bowl".to_owned());
    assert_eq!(draft_entries(&book, Craft::Pottery).len(), 1);
    assert!(draft_entries(&book, Craft::Smithing).is_empty());
}
