//! Where players may put their own furniture down (woodwork plan PR 6).

use super::*;
use crate::door::Side;
use crate::furniture::{
    BenchStyle, Candles, ChairStyle, Furniture, Material, Piece, TableStyle, Wood, footprint,
};

fn upstairs() -> crate::dungeon::Level {
    level(UPSTAIRS).unwrap().level
}

fn room() -> OwnRoom {
    own_rooms()[0]
}

fn piece(furniture: Furniture, size: (u8, u8), at: (i64, i64), facing: Side) -> Piece {
    Piece {
        at,
        size: footprint(furniture, size, facing),
        facing,
        material: Material::Wood(Wood::Oak),
        furniture,
    }
}

const STOOL: Furniture = Furniture::Chair {
    style: ChairStyle::Stool,
    arms: false,
};

/// The room's cells that are free floor.
fn free_cells(level: &crate::dungeon::Level) -> Vec<(i64, i64)> {
    let rect = room().rect;
    (rect.y..rect.y + rect.height)
        .flat_map(|y| (rect.x..rect.x + rect.width).map(move |x| (x, y)))
        .filter(|&cell| crate::furniture::free_for_bench(level, cell))
        .collect()
}

#[test]
fn a_stool_goes_on_free_floor_in_your_own_room_only() {
    let level = upstairs();
    let tier = room().tier;
    let free = free_cells(&level);
    assert!(!free.is_empty());
    let placed = free.iter().filter(|&&at| {
        may_place(
            &level,
            UPSTAIRS,
            tier,
            &piece(STOOL, (1, 1), at, Side::South),
        )
        .is_ok()
    });
    assert!(placed.count() > 0, "nowhere to put a stool");
    let outside = (room().rect.x - 3, room().rect.y);
    let stool = piece(STOOL, (1, 1), outside, Side::South);
    assert_eq!(
        may_place(&level, UPSTAIRS, tier, &stool),
        Err(PlaceRefused::NotYourRoom)
    );
    let other_tier = piece(STOOL, (1, 1), free[0], Side::South);
    assert_eq!(
        may_place(&level, UPSTAIRS, tier + 1, &other_tier),
        Err(PlaceRefused::NotYourRoom)
    );
    assert_eq!(
        may_place(&level, GROUND, tier, &other_tier),
        Err(PlaceRefused::NotYourRoom)
    );
}

#[test]
fn not_on_other_pieces_nor_the_wrong_way_round() {
    let level = upstairs();
    let tier = room().tier;
    let bed = (level.furniture())
        .find(|p| room().rect.contains(p.at.0, p.at.1))
        .expect("the room's bed");
    let on_bed = piece(STOOL, (1, 1), bed.at, Side::South);
    assert_eq!(
        may_place(&level, UPSTAIRS, tier, &on_bed),
        Err(PlaceRefused::NotFree)
    );
    let table = Furniture::Table {
        style: TableStyle::Joined,
    };
    let west = piece(table, (2, 1), free_cells(&level)[0], Side::West);
    assert_eq!(
        may_place(&level, UPSTAIRS, tier, &west),
        Err(PlaceRefused::BadShape)
    );
}

#[test]
fn candles_need_a_table() {
    let mut level = upstairs();
    let tier = room().tier;
    let at = free_cells(&level)[0];
    let candles = Furniture::Candles {
        candles: Candles::Candlestick,
    };
    let lit = piece(candles, (1, 1), at, Side::South);
    assert_eq!(
        may_place(&level, UPSTAIRS, tier, &lit),
        Err(PlaceRefused::NothingUnder)
    );
    let table = Furniture::Table {
        style: TableStyle::Joined,
    };
    level.place_furniture(piece(table, (1, 1), at, Side::East));
    assert_eq!(may_place(&level, UPSTAIRS, tier, &lit), Ok(()));
}

#[test]
fn nothing_cuts_the_room_off_from_its_door() {
    let level = upstairs();
    let tier = room().tier;
    let bench = Furniture::Bench {
        style: BenchStyle::LongStool,
    };
    let sides = [Side::North, Side::East, Side::South, Side::West];
    let mut cut_off = 0;
    for at in free_cells(&level) {
        for facing in sides {
            for long in 1..=3 {
                let bench = piece(bench, (long, 1), at, facing);
                if may_place(&level, UPSTAIRS, tier, &bench) == Err(PlaceRefused::CutsOff) {
                    cut_off += 1;
                }
            }
        }
    }
    assert!(
        cut_off > 0,
        "no bench ever blocks the way: the check never bites"
    );
}
