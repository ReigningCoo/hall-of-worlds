use shared::chest::Stored;
use shared::door::Side;
use shared::dungeon::Level;
use shared::furniture::{Bed, Furniture, FurnitureForm, Holder, PlacedPiece, free_for_bench};
use shared::id::Id;
use shared::inn::{self, OwnRoom, RoomTiers, UPSTAIRS, may_place};
use shared::item::{Item, ItemKind};
use shared::spot::Spot;

use super::bags::{door_corner, spot_for};
use super::{gather_own_room, put_away};
use crate::storage::LevelSave;

fn room(tier: u8) -> OwnRoom {
    (inn::own_rooms().into_iter())
        .find(|room| room.tier == tier)
        .expect("an own room of every tier")
}

fn upstairs() -> Level {
    inn::level(UPSTAIRS).expect("upstairs").level
}

fn ring(n: u128) -> Item {
    Item::new(Id::for_test(n), ItemKind::Ring)
}

/// The first chest of the own room of `tier`, north to south.
fn chest_of(tier: u8) -> ((i64, i64), Stored) {
    chests_of(tier).remove(0)
}

/// Every chest of the own room of `tier`, north to south, empty.
fn chests_of(tier: u8) -> Vec<((i64, i64), Stored)> {
    let mut pieces: Vec<_> = (room(tier).furniture().into_iter())
        .filter(|piece| matches!(piece.furniture, Furniture::Chest { .. }))
        .collect();
    pieces.sort_by_key(|piece| (piece.at.1, piece.at.0));
    pieces.into_iter().map(chest_at).collect()
}

fn chest_at(piece: shared::furniture::Piece) -> ((i64, i64), Stored) {
    let Some(Holder::Store(storage)) = Holder::of(piece.furniture) else {
        panic!("a chest stores things");
    };
    (piece.at, Stored::new(storage))
}

/// The free floor cells of the own room of `tier`, north to south.
fn free_cells(tier: u8) -> Vec<(i64, i64)> {
    let (rect, level) = (room(tier).rect, upstairs());
    (rect.y..rect.y + rect.height)
        .flat_map(|y| (rect.x..rect.x + rect.width).map(move |x| (x, y)))
        .filter(|&cell| free_for_bench(&level, cell))
        .collect()
}

/// Every item kept in a copy: on the ground and in its stores.
fn count(save: &LevelSave) -> usize {
    let ground: usize = save.ground.values().map(Vec::len).sum();
    let stored: usize = save.stores.values().map(|stored| stored.items.len()).sum();
    ground + stored
}

fn two() -> RoomTiers {
    RoomTiers::default().with(2)
}

#[test]
fn nothing_moves_when_all_is_in_the_room_had() {
    let mut save = LevelSave::default();
    let (at, mut stored) = chest_of(1);
    stored.put(ring(1)).unwrap();
    save.stores.insert(at, stored);
    let bag = free_cells(1)[0];
    save.ground.insert(Spot::middle_of(bag), vec![ring(2)]);
    let before = save.clone();
    assert!(!gather_own_room(&mut save, RoomTiers::default()).moved);
    assert_eq!(save, before);
}

#[test]
fn a_chests_things_move_into_the_new_rooms_chest() {
    let mut save = LevelSave::default();
    let (at, mut stored) = chest_of(1);
    stored.put(ring(1)).unwrap();
    save.stores.insert(at, stored);
    assert!(gather_own_room(&mut save, two()).moved);
    assert!(!save.stores.contains_key(&at));
    let (new, _) = chest_of(2);
    let ids: Vec<Id> = save.stores[&new].items().map(|item| item.id).collect();
    assert_eq!(ids, vec![Id::for_test(1)]);
}

#[test]
fn furniture_put_down_comes_back_into_a_chest() {
    let level = upstairs();
    let old = room(1);
    let form = FurnitureForm {
        furniture: Furniture::Bed { bed: Bed::Basket },
        size: (1, 1),
        wood: shared::material::Material::Oak,
    };
    let piece = (free_cells(1).into_iter())
        .map(|at| form.piece(at, Side::South))
        .find(|piece| may_place(&level, UPSTAIRS, old.tier, piece).is_ok())
        .expect("somewhere for a basket");
    let mut save = LevelSave::default();
    let item = Item::new(Id::for_test(9), ItemKind::Bed);
    let by = Id::for_test(10);
    save.placed.push(PlacedPiece { piece, item, by });
    let gathered = gather_own_room(&mut save, two());
    assert_eq!(gathered.lifted, vec![piece]);
    assert!(save.placed.is_empty());
    let all: Vec<Id> = (save.stores.values().flat_map(Stored::items))
        .chain(save.ground.values().flatten())
        .map(|item| item.id)
        .collect();
    assert_eq!(all, vec![Id::for_test(9)]);
}

#[test]
fn bags_keep_their_own_cells_at_the_same_place_from_the_door() {
    let level = upstairs();
    let new = room(2);
    // Two bags in the old room whose places in the new one are free (on
    // any of its cells: a layout may have moved its furniture since).
    let old = room(1).rect;
    let all =
        (old.y..old.y + old.height).flat_map(|y| (old.x..old.x + old.width).map(move |x| (x, y)));
    let froms: Vec<(i64, i64)> = all
        .filter(|&from| {
            let to = spot_for(&new, from);
            new.rect.contains(to.0, to.1) && free_for_bench(&level, to)
        })
        .take(2)
        .collect();
    assert_eq!(froms.len(), 2);
    let mut save = LevelSave::default();
    for (n, &from) in froms.iter().enumerate() {
        save.ground
            .insert(Spot::middle_of(from), vec![ring(n as u128)]);
    }
    gather_own_room(&mut save, two());
    let cells: Vec<(i64, i64)> = save.ground.keys().map(|spot| spot.cell()).collect();
    let wanted: Vec<(i64, i64)> = froms.iter().map(|&from| spot_for(&new, from)).collect();
    let mut sorted = wanted.clone();
    sorted.sort_by_key(|&(x, y)| Spot::middle_of((x, y)));
    assert_eq!(cells, sorted);
    // The door's corner of one room is the door's corner of the other.
    assert_eq!(spot_for(&new, door_corner(&room(1))), door_corner(&new));
}

#[test]
fn a_bag_whose_place_is_taken_goes_to_the_nearest_free_cell() {
    let new = room(2);
    let from = free_cells(1)[0];
    let wanted = spot_for(&new, from);
    let mut save = LevelSave::default();
    // A bag already there (an old save's), and one coming in.
    save.ground.insert(Spot::middle_of(wanted), vec![ring(1)]);
    save.ground.insert(Spot::middle_of(from), vec![ring(2)]);
    gather_own_room(&mut save, two());
    assert_eq!(save.ground.len(), 2);
    let moved = (save.ground.iter())
        .find(|(_, items)| items[0].id == Id::for_test(2))
        .map(|(spot, _)| spot.cell())
        .unwrap();
    assert_ne!(moved, wanted);
    assert!(new.rect.contains(moved.0, moved.1));
    assert!(free_for_bench(&upstairs(), moved));
    let far = (moved.0 - wanted.0).abs().max((moved.1 - wanted.1).abs());
    assert!(far <= 2, "{moved:?} from {wanted:?}");
}

#[test]
fn what_doesnt_fit_makes_one_bag_and_nothing_is_lost() {
    let mut save = LevelSave::default();
    // Every chest but the new room's full: more than its chest takes.
    let mut n = 0;
    for tier in [1, 3, 4] {
        for (at, mut stored) in chests_of(tier) {
            while stored.put(ring(n)).is_ok() {
                n += 1;
            }
            save.stores.insert(at, stored);
        }
    }
    let bags: Vec<(i64, i64)> = free_cells(1);
    for (k, &cell) in bags.iter().enumerate() {
        save.ground
            .insert(Spot::middle_of(cell), vec![ring(10_000 + k as u128)]);
    }
    let before = count(&save);
    gather_own_room(&mut save, two());
    assert_eq!(count(&save), before);
    // The bags kept, and one more for what the chests wouldn't take.
    assert_eq!(save.ground.len(), bags.len() + 1);
    let new = room(2);
    assert!(save.ground.keys().all(|spot| {
        let (x, y) = spot.cell();
        new.rect.contains(x, y)
    }));
}

#[test]
fn an_old_save_with_several_rooms_gathers_into_the_largest() {
    let tiers: RoomTiers = ron::from_str("(bought: 12)").unwrap();
    assert_eq!(tiers.current(), 3);
    let mut save = LevelSave::default();
    let (at, mut stored) = chest_of(2);
    stored.put(ring(1)).unwrap();
    save.stores.insert(at, stored);
    let bag = free_cells(1)[0];
    save.ground.insert(Spot::middle_of(bag), vec![ring(2)]);
    assert!(gather_own_room(&mut save, tiers).moved);
    let (new, _) = chest_of(3);
    assert_eq!(save.stores.keys().copied().collect::<Vec<_>>(), vec![new]);
    let three = room(3);
    let (x, y) = save.ground.keys().next().unwrap().cell();
    assert!(three.rect.contains(x, y));
}

#[test]
fn a_store_kept_for_another_kind_of_piece_is_emptied_into_the_room() {
    // A wardrobe's things kept at the cell of tier 1's chest (a layout moved).
    let mut save = LevelSave::default();
    let (at, _) = chest_of(1);
    let mut wrong = Stored::new(shared::chest::Storage::Wardrobe(
        shared::chest::Wardrobe::Wide,
    ));
    wrong.items.push(shared::item::Placed {
        item: ring(1),
        x: 0,
        y: 0,
        rotation: shared::item::Rotation::ALL[0],
    });
    save.stores.insert(at, wrong);
    assert!(gather_own_room(&mut save, RoomTiers::default()).moved);
    assert!(
        save.stores[&at]
            .items()
            .any(|item| item.id == Id::for_test(1))
    );
    assert_eq!(save.stores[&at].storage, chest_of(1).1.storage);
}

#[test]
fn things_put_away_fill_the_chest_then_lie_by_the_door() {
    let mut save = LevelSave::default();
    let (at, mut stored) = chest_of(1);
    stored.put(ring(1)).unwrap();
    save.stores.insert(at, stored);
    let many = 300;
    put_away(
        &mut save,
        RoomTiers::default(),
        (2..2 + many).map(ring).collect(),
    );
    assert_eq!(count(&save), many as usize + 1, "nothing is lost");
    let kept: Vec<Id> = save.stores[&at].items().map(|item| item.id).collect();
    assert_eq!(kept[0], Id::for_test(1), "what was there stays");
    assert!(kept.len() > 1);
    assert_eq!(save.ground.len(), 1, "one bag");
    let rect = room(1).rect;
    let (x, y) = save.ground.keys().next().unwrap().cell();
    assert!(rect.contains(x, y));
}
