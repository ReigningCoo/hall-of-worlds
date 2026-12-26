use super::*;
use crate::companion::Keeping;
use crate::door::Side;
use crate::furniture::{Bed, FurnitureForm, Material, Wood};
use crate::inn::{OPEN_TIER, level, may_place, waiting_spots};
use crate::item::{Item, ItemKind};

fn upstairs() -> Level {
    level(UPSTAIRS).unwrap().level
}

/// A basket put down in the first own room, where it may go.
fn basket_placed(level: &Level) -> PlacedPiece {
    let room = own_rooms()[0];
    let form = FurnitureForm {
        furniture: Furniture::Bed { bed: Bed::Basket },
        size: (1, 1),
        wood: crate::material::Material::Oak,
    };
    let cells = (room.rect.y..room.rect.y + room.rect.height)
        .flat_map(|y| (room.rect.x..room.rect.x + room.rect.width).map(move |x| (x, y)));
    let piece = cells
        .map(|at| form.piece(at, Side::South))
        .find(|piece| may_place(level, UPSTAIRS, room.tier, piece).is_ok())
        .expect("somewhere for a basket");
    let item = Item::new(crate::id::Id(uuid::Uuid::from_u128(7)), ItemKind::Bed);
    PlacedPiece {
        piece,
        item,
        by: crate::id::Id(uuid::Uuid::from_u128(7)),
    }
}

#[test]
fn a_new_character_keeps_two_hirelings_and_no_pet() {
    let pieces = own_furniture(RoomTiers::default(), &[]);
    assert_eq!(
        Keeping::of(&pieces),
        Keeping {
            beds: 2,
            pet_beds: 0
        }
    );
    let spots = KeptSpots::of(&upstairs(), &pieces);
    assert_eq!(spots.beds.len(), 2);
    assert!(spots.baskets.is_empty());
    // Beside the bed, on free floor in the room.
    let bed = pieces[0];
    let cell = spots.beds[0];
    assert!(
        !bed.covers(cell)
            && bed
                .cells()
                .any(|(x, y)| (x - cell.0).abs() + (y - cell.1).abs() == 1)
    );
    assert_eq!(own_room_at(UPSTAIRS, cell), Some(OPEN_TIER));
}

#[test]
fn a_basket_put_down_keeps_a_pet_in_it() {
    let mut level = upstairs();
    let placed = basket_placed(&level);
    level.place_furniture(placed.piece);
    let pieces = own_furniture(RoomTiers::default(), std::slice::from_ref(&placed));
    assert_eq!(Keeping::of(&pieces).pet_beds, 1);
    let spots = KeptSpots::of(&level, &pieces);
    assert_eq!(spots.baskets, vec![placed.piece.at]);
    assert_eq!(spots.beds.len(), 2);
    assert!(placed.piece.material == Material::Wood(Wood::Oak));
}

#[test]
fn only_the_room_had_keeps_companions() {
    let four = RoomTiers::default().with(crate::inn::CORNER_TIER);
    let pieces = own_furniture(four, &[]);
    assert_eq!(Keeping::of(&pieces).beds, 5);
    let spots = KeptSpots::of(&upstairs(), &pieces);
    assert_eq!(spots.beds.len(), 5);
    // Beside the bed in the room had, the smaller ones given up.
    for cell in spots.beds {
        assert_eq!(own_room_at(UPSTAIRS, cell), Some(crate::inn::CORNER_TIER));
    }
}

/// In every room, those waiting leave the cells before its chests and
/// wardrobe clear, until nowhere else is left.
#[test]
fn nobody_waits_in_front_of_what_opens_while_there_is_other_floor() {
    let level = upstairs();
    for room in own_rooms() {
        let tiers = match room.tier {
            OPEN_TIER => RoomTiers::default(),
            tier => RoomTiers::default().with(tier),
        };
        let fronts: Vec<(i64, i64)> = (room.furniture().iter())
            .filter(|piece| crate::furniture::Holder::of(piece.furniture).is_some())
            .flat_map(|piece| piece.cells().map(move |cell| piece.facing.beside(cell)))
            .collect();
        assert!(!fronts.is_empty());
        let all = waiting_spots(&level, tiers, &[], usize::MAX);
        let clear = (all.iter())
            .take_while(|cell| !fronts.contains(cell))
            .count();
        assert!(clear >= 2, "{room:?}");
        // They are better than nowhere, so they come last.
        assert!(all[clear..].iter().all(|cell| fronts.contains(cell)));
        assert!(clear < all.len(), "{room:?}");
    }
}
