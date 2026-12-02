use shared::craft::{Draft, dev_work_piece, new_work_piece};
use shared::creature::CreatureKind;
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

#[test]
fn the_output_is_the_next_blank_or_the_finished_item() {
    let longsword = draft(ItemKind::Longsword);
    let who = (CreatureKind::Human, Id::stand_in(9));
    let next = output_item(
        (Some(&blank()), None),
        &longsword,
        (false, Quality::Rare),
        who,
    );
    let next = next.unwrap();
    assert_eq!(next.kind, ItemKind::WorkPiece);
    assert_eq!(next.quality, Some(Quality::Rare));
    assert_eq!(next.work().unwrap().stage, 2);
    let done = output_item(
        (Some(&blank()), None),
        &longsword,
        (true, Quality::Rare),
        who,
    );
    assert_eq!(done.map(|item| item.kind), Some(ItemKind::Longsword));
    let none = output_item((None, None), &longsword, (false, Quality::Common), who);
    assert!(none.is_none(), "no material to make it of");
    let of_stock = output_item(
        (None, Some(Material::Iron)),
        &longsword,
        (false, Quality::Common),
        who,
    );
    assert_eq!(
        of_stock.and_then(|item| item.work().map(|w| w.material)),
        Some(Material::Iron)
    );
}
