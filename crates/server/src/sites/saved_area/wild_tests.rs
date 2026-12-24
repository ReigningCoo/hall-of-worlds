use std::collections::{BTreeSet, VecDeque};

use shared::dungeon::Level;
use shared::protocol::{ClientMessage, SavedAreaAsk};
use shared::saved_area::SavedArea;
use shared::site::DevMobs;

use super::{capture, key_of, read};
use crate::connections::tests::TestClient;
use crate::sites::area_level;
use crate::storage::SiteId;
use crate::storage::tests::TestFolder;

/// Explored into the wilderness from where they started, Saved Areas kept in
/// `folder`.
fn in_the_wild(folder: &TestFolder) -> TestClient {
    let mut test = TestClient::new();
    test.world.saved_areas.use_folder(folder.0.clone());
    test.send(&[ClientMessage::Down]);
    let visit = test.client.visit.as_ref().expect("exploring");
    assert!(visit.is_wilderness());
    test
}

fn captured(test: &mut TestClient, size: u16) -> SavedArea {
    capture(&test.client, &mut test.world, "wild", size).expect("captured")
}

#[test]
fn a_square_is_the_size_asked_round_the_player_with_stairs_where_they_stand() {
    let folder = TestFolder::new();
    let mut test = in_the_wild(&folder);
    let at = test.client.visit.as_ref().unwrap().position();
    let area = captured(&mut test, 0);
    assert_eq!(area.levels.len(), 1);
    let level = &area.levels[0];
    assert_eq!(level.bounds, (at.0 - 32, at.1 - 32, 64, 64));
    assert_eq!(level.stairs.len(), 1, "{:?}", level.stairs);
    assert_eq!((level.stairs[0].x, level.stairs[0].y), at);
    assert_eq!(level.entrance, Some(at));
    assert!(area.check().is_empty(), "{:?}", area.check());
    let small = captured(&mut test, 16);
    assert_eq!(small.levels[0].bounds.2, 16);
    for size in [8, 300] {
        assert!(capture(&test.client, &mut test.world, "wild", size).is_err());
    }
}

#[test]
fn its_heights_are_the_lands_as_the_wilderness_draws_them() {
    let folder = TestFolder::new();
    let mut test = in_the_wild(&folder);
    let visit = test.client.visit.as_ref().unwrap();
    let at = visit.position();
    // Stairs' cells are kept level, so their corners may differ.
    let mut stairs: BTreeSet<(i64, i64)> =
        (visit.level.stairs.iter()).map(|s| (s.x, s.y)).collect();
    stairs.insert(at);
    let area = captured(&mut test, 128);
    let saved = area.levels[0].relief(0).unwrap().expect("heights kept");
    let live = area_level(&mut test.world, at, 2).relief;
    let (min_x, min_y, width, height) = saved.bounds();
    let mut checked = 0;
    for y in min_y..=min_y + height {
        for x in min_x..=min_x + width {
            let touches =
                |(sx, sy): &(i64, i64)| (x - 1..=x).contains(sx) && (y - 1..=y).contains(sy);
            if stairs.iter().any(touches) {
                continue;
            }
            assert_eq!(saved.corner(x, y), live.corner(x, y), "corner {x}, {y}");
            checked += 1;
        }
    }
    assert!(checked > 128 * 128);
}

#[test]
fn everything_walkable_is_reached_from_the_stairs_or_reported() {
    let folder = TestFolder::new();
    let mut test = in_the_wild(&folder);
    let area = captured(&mut test, 128);
    let site_level = area.levels[0].site_level(0).unwrap();
    let stairs = (site_level.stairs[0].x, site_level.stairs[0].y);
    let level = &site_level.level;
    let reached = reached_from(level, stairs);
    let walkable = walkable_cells(level);
    let cut_off: Vec<_> = walkable.difference(&reached).collect();
    if !cut_off.is_empty() {
        eprintln!(
            "{} of {} walkable cells not reached from the stairs, such as {:?}",
            cut_off.len(),
            walkable.len(),
            &cut_off[..cut_off.len().min(10)]
        );
    }
    assert!(
        cut_off.len() * 10 < walkable.len(),
        "most of the square is reached"
    );
}

fn walkable_cells(level: &Level) -> BTreeSet<(i64, i64)> {
    let (min_x, min_y, width, height) = level.bounds();
    (min_y..min_y + height)
        .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
        .filter(|&(x, y)| level.cell(x, y).is_walkable())
        .collect()
}

/// The walkable cells reached from `from` by steps, jumping one jumpable
/// cell (water, a hole, a fence) at a time.
fn reached_from(level: &Level, from: (i64, i64)) -> BTreeSet<(i64, i64)> {
    let mut reached = BTreeSet::from([from]);
    let mut next = VecDeque::from([from]);
    while let Some((x, y)) = next.pop_front() {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let over = (x + dx, y + dy);
                let mut tries = vec![over];
                if level.cell(over.0, over.1).is_jumpable() {
                    tries.push((x + 2 * dx, y + 2 * dy));
                }
                for to in tries {
                    if level.cell(to.0, to.1).is_walkable() && reached.insert(to) {
                        next.push_back(to);
                    }
                }
            }
        }
    }
    reached
}

#[test]
fn a_wild_square_loads_as_saved_and_its_moves_go_by_its_heights() {
    let folder = TestFolder::new();
    let mut test = in_the_wild(&folder);
    let ask = SavedAreaAsk::Save {
        name: "hill".into(),
        size: 48,
        overwrite: false,
    };
    test.send(&[ClientMessage::DevSavedArea(ask)]);
    let saved = read(&folder.0, "hill").expect("written");
    let ask = SavedAreaAsk::Enter {
        name: "hill".into(),
        mobs: DevMobs::Default,
    };
    test.send(&[ClientMessage::DevSavedArea(ask)]);
    let visit = test.client.visit.as_ref().expect("in it");
    assert_eq!(visit.id, SiteId::Saved(key_of("hill")));
    let stairs = &saved.levels[0].stairs[0];
    assert_eq!(visit.position(), (stairs.x, stairs.y));
    let place = visit.population();
    let relief = test.world.populations.0[&place].relief().cloned();
    assert_eq!(relief, saved.levels[0].relief(0).unwrap());
    let again = captured(&mut test, 0);
    assert_eq!(again.levels[0].cells, saved.levels[0].cells);
    assert_eq!(again.levels[0].heights, saved.levels[0].heights);
}
