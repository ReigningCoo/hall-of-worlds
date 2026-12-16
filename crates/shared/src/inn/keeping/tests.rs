use super::*;
use crate::companion::Keeping;
use crate::door::Side;
use crate::furniture::{Bed, FurnitureForm, Material, Wood};
use crate::inn::{OPEN_TIER, level, may_place};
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
fn a_new_character_keeps_one_hireling_and_no_pet() {
    let pieces = own_furniture(RoomTiers::default(), &[]);
    assert_eq!(
        Keeping::of(&pieces),
        Keeping {
            beds: 1,
            pet_beds: 0
        }
    );
    let spots = KeptSpots::of(&upstairs(), &pieces);
    assert_eq!(spots.beds.len(), 1);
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
    assert_eq!(spots.beds.len(), 1);
    assert!(placed.piece.material == Material::Wood(Wood::Oak));
}

#[test]
fn every_tier_bought_brings_its_bed() {
    let all = (2..=crate::inn::CORNER_TIER).fold(RoomTiers::default(), RoomTiers::with);
    let pieces = own_furniture(all, &[]);
    assert_eq!(Keeping::of(&pieces).beds, crate::inn::CORNER_TIER);
    let spots = KeptSpots::of(&upstairs(), &pieces);
    assert_eq!(spots.beds.len(), usize::from(crate::inn::CORNER_TIER));
    // Each beside a bed in a room of a tier bought.
    for cell in spots.beds {
        assert!(own_room_at(UPSTAIRS, cell).is_some_and(|tier| all.has(tier)));
    }
}
