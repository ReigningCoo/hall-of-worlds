use std::collections::BTreeSet;

use super::spots::*;
use super::upstairs::size as tier_size;
use super::*;
use crate::dungeon::{Cell, Level, RoomId};
use crate::site::SiteLevel;

fn floor(index: u32) -> SiteLevel {
    level(index).expect("a floor")
}

/// A number summing up a floor (cells, rooms, doors, locks, stairs), for the
/// golden test.
fn fingerprint(site_level: &SiteLevel) -> u64 {
    let level = &site_level.level;
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let mut add = |value: u64| hash = (hash ^ value).wrapping_mul(0x0000_0100_0000_01b3);
    for y in 0..DEPTH {
        for x in 0..WIDTH {
            add(level.cell(x, y) as u64);
            add(level.room(x, y).map_or(u64::MAX, |r| r.0 as u64));
            add(u64::from(level.is_shut(x, y)) | u64::from(level.is_locked(x, y)) << 1);
        }
    }
    for stairs in &site_level.stairs {
        add(stairs.x as u64);
        add(stairs.y as u64);
    }
    hash
}

/// The cells that can be walked to from `from`, opening every door that
/// isn't locked on the way.
fn reached(level: &Level, from: (i64, i64)) -> BTreeSet<(i64, i64)> {
    let open = level.with_doors_open();
    let mut seen = BTreeSet::from([from]);
    let mut stack = vec![from];
    while let Some((x, y)) = stack.pop() {
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let next = (x + dx, y + dy);
            if open.is_walkable(next.0, next.1) && seen.insert(next) {
                stack.push(next);
            }
        }
    }
    seen
}

fn walkable(level: &Level) -> BTreeSet<(i64, i64)> {
    (0..DEPTH)
        .flat_map(|y| (0..WIDTH).map(move |x| (x, y)))
        .filter(|&(x, y)| level.with_all_doors_open().is_walkable(x, y))
        .collect()
}

fn room_of(index: u32, kind: RoomKind) -> Vec<InnRoom> {
    rooms(index)
        .into_iter()
        .filter(|room| room.kind == kind)
        .collect()
}

/// Changing the inn's shape changes this: only on purpose.
#[test]
fn golden_fingerprints() {
    let prints = [GROUND, UPSTAIRS, LOWER].map(|index| fingerprint(&floor(index)));
    assert_eq!(
        prints,
        [
            4413404582720888112,
            7522159497839831744,
            8110240530337482271
        ],
        "{prints:?}"
    );
    assert!(level(FLOORS).is_none());
    assert!(rooms(FLOORS).is_empty());
}

#[test]
fn everything_reached_but_the_treasury() {
    let ground = floor(GROUND);
    let from = ground.entrance.expect("an entrance");
    assert_eq!(from, ARRIVAL);
    let got = reached(&ground.level, from);
    let treasury = &room_of(GROUND, RoomKind::Treasury)[0];
    let expected: BTreeSet<_> = (walkable(&ground.level).into_iter())
        .filter(|&(x, y)| !treasury.contains(x, y) && (x, y) != TREASURY_DOOR)
        .collect();
    assert_eq!(got, expected);
    // Upstairs: the corridors and the one own room open to everyone, its
    // door too; the other bedrooms are locked.
    let up = floor(UPSTAIRS);
    let open = &own_rooms()[0];
    assert_eq!(open.tier, OPEN_TIER);
    let corridor = &room_of(UPSTAIRS, RoomKind::Corridor)[0];
    let expected: BTreeSet<_> = (walkable(&up.level).into_iter())
        .filter(|&(x, y)| {
            corridor.contains(x, y) || open.rect.contains(x, y) || (x, y) == open.door
        })
        .collect();
    assert_eq!(reached(&up.level, STAIRS), expected);
}

#[test]
fn stairs_join_the_floors_on_one_cell() {
    let (ground, up) = (floor(GROUND), floor(UPSTAIRS));
    assert_eq!(ground.stairs.len(), 2);
    assert_eq!(up.stairs.len(), 1);
    assert_eq!((ground.stairs[0].x, ground.stairs[0].y), STAIRS);
    assert_eq!((up.stairs[0].x, up.stairs[0].y), STAIRS);
    assert_eq!(ground.stairs[0].to, crate::site::Exit::Level(UPSTAIRS));
    assert_eq!(up.stairs[0].to, crate::site::Exit::Level(GROUND));
    assert!(ground.level.is_walkable(STAIRS.0, STAIRS.1));
    assert!(up.level.is_walkable(STAIRS.0, STAIRS.1));
    assert!(up.entrance.is_none());
}

#[test]
fn stairs_join_the_kitchen_and_the_lower_floor_on_one_cell() {
    let (ground, below) = (floor(GROUND), floor(LOWER));
    let (down, up) = (ground.stairs[1], below.stairs[0]);
    assert_eq!(below.stairs.len(), 1);
    assert_eq!(((down.x, down.y), (up.x, up.y)), (STAIR_DOWN, STAIR_DOWN));
    assert_eq!(down.direction, StairsDirection::Down);
    assert_eq!(up.direction, StairsDirection::Up);
    assert_eq!(down.to, Exit::Level(LOWER));
    assert_eq!(up.to, Exit::Level(GROUND));
    assert!(STAIR_DOWN_CORNER.contains(STAIR_DOWN.0, STAIR_DOWN.1));
    assert!(below.entrance.is_none());
    // The client and server know the last level for one below the ground.
    let site = site();
    assert_eq!(site.levels(), FLOORS);
    assert!(site.has_basement() && site.is_underground(LOWER));
    assert!(!site.is_underground(UPSTAIRS));
}

/// The lower floor as the owner laid it out: the circle's room 21 across in
/// the middle, its walls 3 thick with one way in from the north, a corridor
/// 2 wide all round it, and 11 rooms of the staff's.
#[test]
fn lower_floor_layout() {
    let below = floor(LOWER);
    let level = &below.level;
    let circle = &room_of(LOWER, RoomKind::Circle)[0];
    assert_eq!((CIRCLE.width, CIRCLE.height), (21, 21));
    assert_eq!(CIRCLE.x + CIRCLE.width / 2, MIDDLE_X);
    let (x1, y1) = (CIRCLE.x + CIRCLE.width, CIRCLE.y + CIRCLE.height);
    let corridor = &room_of(LOWER, RoomKind::Corridor)[0];
    for y in CIRCLE.y - 5..y1 + 5 {
        for x in CIRCLE.x - 5..x1 + 5 {
            let out = (CIRCLE.x - x)
                .max(x + 1 - x1)
                .max(CIRCLE.y - y)
                .max(y + 1 - y1);
            match out {
                ..=0 if in_circle(x, y) => assert!(circle.contains(x, y)),
                ..=0 => assert_eq!(level.cell(x, y), Cell::Wall, "{x}, {y}"),
                1..=3 if CIRCLE_ENTRANCE.contains(x, y) => assert!(circle.contains(x, y)),
                1..=3 => assert_eq!(level.cell(x, y), Cell::Wall, "{x}, {y}"),
                _ => assert!(corridor.contains(x, y), "{x}, {y}"),
            }
        }
    }
    // Its outer ring of runes, 7.85 cells from the middle (endgame.md), with
    // 2 cells to walk round it: no wall is nearer than 9.85.
    let middle = (MIDDLE_X, CIRCLE.y + CIRCLE.height / 2);
    for y in CIRCLE.y..y1 {
        for x in CIRCLE.x..x1 {
            // Twice as far as the nearest corner of the cell, each way.
            let near = |a: i64, b: i64| (2 * (a - b).abs() - 1).max(0);
            let (dx, dy) = (near(x, middle.0), near(y, middle.1));
            assert!(in_circle(x, y) || 100 * (dx * dx + dy * dy) >= 197 * 197);
        }
    }
    let count = |whose| room_of(LOWER, RoomKind::StaffRoom(whose)).len();
    use StaffRoom::*;
    assert_eq!(
        [Cook, Waiter, Barkeep, Garrick, Nobody].map(count),
        [3, 4, 2, 1, 1]
    );
    let count = |kind| room_of(LOWER, kind).len();
    use RoomKind::{Bunkroom, CommonRoom, Linen, Store, WashRoom};
    let others = [CommonRoom, Bunkroom, Store, WashRoom, Linen];
    assert_eq!(others.map(count), [1, 2, 2, 1, 1]);
    // Nothing is locked: everywhere can be got to from the stairs.
    assert_eq!(reached(level, STAIR_DOWN), walkable(level));
}

#[test]
fn new_characters_start_in_the_main_room() {
    let main = room_of(GROUND, RoomKind::Main);
    assert!(main.iter().any(|room| room.contains(START.0, START.1)));
    assert!(floor(GROUND).level.is_walkable(START.0, START.1));
}

#[test]
fn rooms_are_marked_on_their_cells() {
    for index in [GROUND, UPSTAIRS, LOWER] {
        let site_level = floor(index);
        let level = &site_level.level;
        let all = rooms(index);
        for (n, room) in all.iter().enumerate() {
            assert_eq!(room.id, RoomId(n as u16 + 1));
            for y in 0..DEPTH {
                for x in 0..WIDTH {
                    let inside = room.contains(x, y);
                    assert_eq!(level.room(x, y) == Some(room.id), inside, "{x}, {y}");
                    if inside {
                        assert_eq!(level.cell(x, y), Cell::Floor);
                    }
                }
            }
        }
        // The outer wall all round, and no windows out.
        for x in 0..WIDTH {
            for y in [0, DEPTH - 1] {
                let cell = level.cell(x, y);
                assert!(cell == Cell::Wall || (x, y) == ENTRANCE && index == GROUND);
            }
        }
        for y in 0..DEPTH {
            for x in [0, WIDTH - 1] {
                assert_eq!(level.cell(x, y), Cell::Wall);
            }
        }
    }
}

#[test]
fn ground_floor_layout() {
    let ground = floor(GROUND);
    let level = &ground.level;
    let foyer = &room_of(GROUND, RoomKind::Foyer)[0];
    assert_eq!((FOYER.width, FOYER.height), (3, 3));
    assert!(foyer.contains(ARRIVAL.0, ARRIVAL.1) && foyer.contains(ARCHWAY.0, ARCHWAY.1));
    assert_eq!(level.cell(ENTRANCE.0, ENTRANCE.1), Cell::Door);
    assert!(level.is_shut(ENTRANCE.0, ENTRANCE.1));
    assert_eq!(level.cell(ARCHWAY.0, ARCHWAY.1), Cell::Floor);
    // Private rooms (doored) and booths (open), all one size.
    let private = room_of(GROUND, RoomKind::PrivateRoom);
    let booths = room_of(GROUND, RoomKind::Booth);
    assert_eq!((private.len(), booths.len()), (7, 7));
    for room in private.iter().chain(&booths) {
        assert_eq!(room.area(), private[0].area());
    }
    assert!(private.iter().all(|room| room.door.is_some()));
    assert!(booths.iter().all(|room| room.door.is_none()));
    // The bar between the rows: its counter, the gap and the storage in the
    // main room, the stairs and tables' place too.
    let main = &room_of(GROUND, RoomKind::Main)[0];
    for rect in [STORAGE, BAR_GAP, BAR, BACK_FIREPLACE, TABLES] {
        assert!(cells(rect).all(|(x, y)| main.contains(x, y)), "{rect:?}");
    }
    assert!(main.contains(STAIRS.0, STAIRS.1) && TABLES.contains(STAIRS.0, STAIRS.1));
    // The bar stops 3 cells short of the room's sides, open to get behind.
    for x in (STORAGE.x..BAR.x).chain(BAR.x + BAR.width..STORAGE.x + STORAGE.width) {
        assert!(main.contains(x, BAR.y) && level.cell(x, BAR.y) == Cell::Floor);
    }
    assert_eq!(BAR.x - STORAGE.x, 3);
    assert_eq!(STORAGE.x + STORAGE.width - (BAR.x + BAR.width), 3);
    for rect in FRONT_FIREPLACES {
        assert!(cells(rect).all(|(x, y)| main.contains(x, y)));
        assert!(cells(rect).all(|(x, y)| level.cell(x, y + 1) == Cell::Wall));
    }
    assert!(cells(STORAGE).all(|(x, y)| level.cell(x, y - 1) == Cell::Wall));
    // An archway 2 high (kitchen floor, no door) and a door from behind the
    // bar into the kitchen and the brewing room.
    let kitchen = &room_of(GROUND, RoomKind::Kitchen)[0];
    let brewing = &room_of(GROUND, RoomKind::Brewing)[0];
    let ageing = &room_of(GROUND, RoomKind::Ageing)[0];
    for (kx, ky) in cells(KITCHEN_ARCH) {
        assert!(kitchen.contains(kx, ky) && level.cell(kx, ky) == Cell::Floor);
        assert!(kitchen.contains(kx - 1, ky) && BAR_GAP.contains(kx + 1, ky));
    }
    assert_eq!(KITCHEN_ARCH.height, 2);
    let (bx, by) = BREWING_DOOR;
    assert!(brewing.contains(bx + 1, by) && BAR_GAP.contains(bx - 1, by));
    let (ax, ay) = AGEING_DOOR;
    assert!(ageing.contains(ax - 1, ay) && brewing.contains(ax + 1, ay));
    assert!(cells(STAIR_DOWN_CORNER).all(|(x, y)| kitchen.contains(x, y)));
    // The treasury: 5 × 5, locked, a window either side of its door into
    // the kitchen.
    let treasury = &room_of(GROUND, RoomKind::Treasury)[0];
    assert_eq!(treasury.rects, [TREASURY]);
    assert_eq!((TREASURY.width, TREASURY.height), (5, 5));
    assert_eq!(treasury.door, Some(TREASURY_DOOR));
    assert!(level.is_locked(TREASURY_DOOR.0, TREASURY_DOOR.1));
    let (tx, ty) = TREASURY_DOOR;
    assert!(kitchen.contains(tx, ty + 1) && treasury.contains(tx, ty - 1));
    for (x, y) in TREASURY_WINDOWS {
        assert_eq!(level.cell(x, y), Cell::Window);
        assert!(kitchen.contains(x, y + 1) && treasury.contains(x, y - 1));
    }
}

#[test]
fn upstairs_bedrooms_grow_away_from_the_stairs() {
    let up = floor(UPSTAIRS);
    let corridor = &room_of(UPSTAIRS, RoomKind::Corridor)[0];
    assert!(corridor.contains(STAIRS.0, STAIRS.1));
    let bedrooms: Vec<_> = rooms(UPSTAIRS)
        .into_iter()
        .filter(|room| {
            matches!(
                room.kind,
                RoomKind::Bedroom { .. } | RoomKind::OwnRoom { .. }
            )
        })
        .collect();
    assert!(bedrooms.len() >= 24, "{}", bedrooms.len());
    let tier = |room: &InnRoom| match room.kind {
        RoomKind::Bedroom { tier } | RoomKind::OwnRoom { tier } => tier,
        _ => unreachable!(),
    };
    let size = |t: u8| (bedrooms.iter().filter(move |r| tier(r) == t)).map(InnRoom::area);
    for t in 1..CORNER_TIER {
        let biggest = size(t).max().expect("rooms of each tier");
        let next_least = size(t + 1).min().expect("rooms of each tier");
        assert!(biggest < next_least, "tier {t}");
    }
    for room in &bedrooms {
        let (x, y) = room.door.expect("a door");
        assert_eq!(up.level.cell(x, y), Cell::Door);
        let beside = [(0, -1), (1, 0), (0, 1), (-1, 0)].map(|(dx, dy)| (x + dx, y + dy));
        assert!(beside.iter().any(|&(x, y)| corridor.contains(x, y)));
        assert!(beside.iter().any(|&(x, y)| room.contains(x, y)));
    }
    // The H's corridors are 2 wide.
    for rect in &corridor.rects {
        assert_eq!(rect.width.min(rect.height), 2);
    }
    // Every tier one size, as many as the owner's layout (2026-12-17) has.
    for (t, count) in [(1, 20), (2, 14), (3, 4), (4, 2)] {
        let (long, deep) = tier_size(t);
        let of_tier: Vec<_> = bedrooms.iter().filter(|r| tier(r) == t).collect();
        assert_eq!(of_tier.len(), count, "tier {t}");
        for room in of_tier {
            let rect = room.rects[0];
            let mut sides = [rect.width, rect.height];
            sides.sort();
            let mut want = [long, deep];
            want.sort();
            assert_eq!(sides, want, "tier {t}");
        }
    }
}

fn cells(rect: crate::site::Rect) -> impl Iterator<Item = (i64, i64)> {
    (rect.y..rect.y + rect.height)
        .flat_map(move |y| (rect.x..rect.x + rect.width).map(move |x| (x, y)))
}

/// The Astrolabe stands across the foyer from the table: solid, seen over, and
/// with room to pass for all who come in.
#[test]
fn the_astrolabe_stops_steps_but_leaves_room_to_pass() {
    use crate::clearance::check_segment;
    use crate::creature::Size;
    use crate::spot::Spot;

    let ground = floor(GROUND);
    let piece = astrolabe();
    let foyer = &room_of(GROUND, RoomKind::Foyer)[0];
    for (x, y) in piece.cells() {
        assert!(foyer.contains(x, y));
        assert!(!ground.level.is_walkable(x, y));
        assert_eq!(ground.level.cell(x, y), Cell::Floor, "seen over");
        // From straight in front, one can't step onto it.
        let front = Spot::middle_of((x - 1, y));
        assert!(ground.level.is_walkable(x - 1, y));
        let onto = check_segment(&ground.level, Size::Medium, front, Spot::middle_of((x, y)));
        assert!(onto.is_none());
    }
    let past = |size: Size| {
        let (from, to) = (Spot::middle_of(ARRIVAL), Spot::middle_of(ARCHWAY));
        check_segment(&ground.level, size, from, to)
    };
    for size in [Size::Small, Size::Medium, Size::Large] {
        let passage = past(size).expect("a way past");
        assert_eq!(passage.squeeze_per_mille, 1000, "{size:?}");
    }
    assert!(past(Size::Huge).is_some());
}

/// Prints every floor (run with `cargo test -p shared print_inn --
/// --ignored --nocapture`): `#` wall, `+` door (`L` locked), `=` window,
/// `<` the stairs, `.` floor, rooms by a letter each.
#[test]
#[ignore]
fn print_inn() {
    for index in [GROUND, UPSTAIRS, LOWER] {
        let site_level = floor(index);
        let level = &site_level.level;
        println!("Floor {index}:");
        for y in 0..DEPTH {
            let row: String = (0..WIDTH)
                .map(|x| match level.cell(x, y) {
                    _ if site_level.stairs.iter().any(|s| (s.x, s.y) == (x, y)) => '<',
                    Cell::Wall => '#',
                    Cell::Door if level.is_locked(x, y) => 'L',
                    Cell::Door => '+',
                    Cell::Window => '=',
                    _ => level.room(x, y).map_or('.', |r| {
                        let letters = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKMNOPQRSTUVWXYZ";
                        letters[(r.0 as usize - 1) % letters.len()] as char
                    }),
                })
                .collect();
            println!("{row}");
        }
    }
}

/// Everything on the ground floor can be got to without crossing a fire
/// (its hearths and fireplaces are always lit), and nobody arrives, sits or
/// takes the stairs in one.
#[test]
fn nothing_at_the_inn_is_behind_or_in_a_fire() {
    let floor = floor(GROUND).level;
    let fires: BTreeSet<(i64, i64)> = (floor.furniture())
        .flat_map(|piece| piece.fire_cells().collect::<Vec<_>>())
        .collect();
    assert!(!fires.is_empty());
    let open = floor.with_doors_open();
    let mut seen = BTreeSet::from([START]);
    let mut stack = vec![START];
    while let Some((x, y)) = stack.pop() {
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            let next = (x + dx, y + dy);
            let free = open.is_walkable(next.0, next.1) && !fires.contains(&next);
            if free && seen.insert(next) {
                stack.push(next);
            }
        }
    }
    let mut left = reached(&floor, START);
    left.retain(|cell| !seen.contains(cell) && !fires.contains(cell));
    assert!(left.is_empty(), "cut off by fires: {left:?}");
    for cell in [START, ARRIVAL, ENTRANCE, STAIRS] {
        assert!(!fires.contains(&cell), "{cell:?}");
    }
    assert!(seats().iter().all(|seat| !fires.contains(&seat.at)));
}
