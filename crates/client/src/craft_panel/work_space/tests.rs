use shared::craft::{Draft, dev_work_piece, new_work_piece};
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::RollRequest;
use shared::material::Material;

use super::*;

fn blank() -> Item {
    let form = dev_work_piece(Some(Material::Iron)).unwrap();
    new_work_piece(form, Quality::Common, Id::stand_in(5), None)
}

fn draft(kind: ItemKind) -> Draft {
    Draft::new(kind, None, RollRequest::default())
}

#[test]
fn a_work_piece_box_takes_only_a_blank_of_the_drafts_kind() {
    let longsword = draft(ItemKind::Longsword);
    assert_eq!(work_refusal(&blank(), Some(&longsword)), Ok(()));
    assert_eq!(work_refusal(&blank(), None), Ok(()));
    assert!(work_refusal(&blank(), Some(&draft(ItemKind::Dagger))).is_err());
    assert!(work_refusal(&Item::new(Id::stand_in(6), ItemKind::Dagger), None).is_err());
}
