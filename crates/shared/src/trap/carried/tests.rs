use super::*;
use crate::item::ItemKind;
use crate::item_form::{RollRequest, give_form_to};
use crate::rng::Seed;
use crate::trap::{Device, TriggerItem};

fn made(kind: ItemKind, piece: TrapPiece) -> Item {
    let request = RollRequest {
        trap: Some(piece),
        ..RollRequest::NONE
    };
    let mut item = Item::new(Id::for_test(1), kind);
    give_form_to(&mut item, None, Seed::new(3), &request, &mut || {
        Id::for_test(2)
    })
    .unwrap();
    item
}

#[test]
fn trap_and_trigger_items_can_be_set() {
    let snare = made(ItemKind::Trap, TrapPiece::Device(Device::Snare));
    let carried = CarriedTrap::of(&snare).unwrap();
    assert_eq!(carried.piece, TrapPiece::Device(Device::Snare));
    assert_eq!(carried.item, snare.id);
    let wire = TrapPiece::Trigger(TriggerItem::Tripwire);
    assert!(CarriedTrap::of(&made(ItemKind::TrapTrigger, wire)).is_some());
    assert_eq!(
        CarriedTrap::of(&Item::new(Id::for_test(9), ItemKind::Flour)),
        None
    );
}

#[test]
fn triggers_go_only_on_the_ground() {
    let wire = TrapPiece::Trigger(TriggerItem::PressurePlate);
    assert_eq!(wire.mounts(), &[Mount::Ground]);
    let arrows = TrapPiece::Device(Device::ArrowTrap);
    assert!(arrows.mounts().contains(&Mount::Wall));
}
