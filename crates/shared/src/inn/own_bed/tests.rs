use super::*;
use crate::inn::{CORNER_TIER, OPEN_TIER};

#[test]
fn everyone_wakes_on_free_floor_beside_their_own_bed() {
    let up = level(UPSTAIRS).unwrap().level;
    for tier in OPEN_TIER..=CORNER_TIER {
        let tiers = RoomTiers::default().with(tier);
        let cell = waking_cell(tiers, &[]).expect("somewhere to wake");
        assert_eq!(own_room_at(UPSTAIRS, cell), Some(tier));
        assert!(free_for_bench(&up, cell), "tier {tier}: {cell:?}");
        let bed = own_bed_by(UPSTAIRS, cell).expect("beside their bed");
        assert!(matches!(bed.furniture, Furniture::Bed { bed } if !bed.is_for_pets()));
        assert!(own_bed_by(crate::inn::GROUND, cell).is_none());
    }
}

#[test]
fn the_widest_bed_is_theirs() {
    let bed = bed_in(CORNER_TIER).unwrap();
    assert_eq!(bed.furniture, Furniture::Bed { bed: Bed::Double });
}

#[test]
fn furniture_put_down_beside_it_is_kept_clear_of_where_it_can_be() {
    let tiers = RoomTiers::default();
    let usual = waking_cell(tiers, &[]).unwrap();
    let in_the_way = |at| PlacedPiece {
        piece: Piece {
            at,
            size: (1, 1),
            ..bed_in(OPEN_TIER).unwrap()
        },
        item: crate::item::Item::new(crate::id::Id::for_test(1), crate::item::ItemKind::Bed),
        by: crate::id::Id::for_test(2),
    };
    let one = [in_the_way(usual)];
    let other = waking_cell(tiers, &one).unwrap();
    assert_ne!(other, usual);
    // Nowhere free at all: among the furniture, still in their room.
    let both = [in_the_way(usual), in_the_way(other)];
    let last = waking_cell(tiers, &both).unwrap();
    assert_eq!(own_room_at(UPSTAIRS, last), Some(OPEN_TIER));
}
