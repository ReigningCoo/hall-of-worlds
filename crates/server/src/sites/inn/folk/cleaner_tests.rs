use shared::creature::Size;
use shared::dungeon::Cell;
use shared::inn::{GROUND, MessKind, MessMark};
use shared::item::{Item, ItemKind};
use shared::spot::Spot;

use super::staff_tests::folk;
use super::tests::{in_the_inn, population, run};
use super::{InnRole, Job};
use crate::connections::tests::TestClient;
use crate::storage::SiteId;

/// A free floor cell in the main room: a table's corner.
fn free_cell(test: &TestClient, place: (SiteId, u32), which: usize) -> (i64, i64) {
    let corners = folk(test, place).posts.corners.iter().flatten();
    corners
        .map(|post| post.at)
        .nth(which)
        .expect("a table's corner")
}

fn cleaners(test: &TestClient, place: (SiteId, u32)) -> usize {
    (population(test, place).mobs.iter())
        .filter(|mob| mob.inn == Some(InnRole::Staff(Job::Cleaner)))
        .count()
}

#[test]
fn patrons_getting_up_leave_mess_on_free_floor_beside_their_seats() {
    let (mut test, place) = in_the_inn();
    let populations = &mut test.world.populations;
    let (mobs, folks) = (&populations.0, &mut populations.3.0);
    let population = &mobs[&place];
    let folk = folks.get_mut(&place).expect("folk");
    for tick in 0..200 {
        folk.leave_mess(population, tick as usize % folk.seats.len(), tick);
    }
    let mess = &folk.tidy.mess;
    assert!(mess.len() >= 20, "{} marks", mess.len());
    assert!(mess.len() <= super::mess::MOST);
    assert!(mess.iter().any(|mark| mark.kind == MessKind::Spill));
    assert!(mess.iter().any(|mark| mark.kind == MessKind::Crumbs));
    let level = population.level();
    for mark in mess {
        let (x, y) = mark.at;
        assert_eq!(level.cell(x, y), Cell::Floor, "{mark:?}");
        assert!(level.furniture_at(x, y).is_none(), "{mark:?}");
        let near =
            |seat: &shared::inn::Seat| (seat.at.0 - x).abs() <= 1 && (seat.at.1 - y).abs() <= 1;
        assert!(folk.seats.iter().any(near), "{mark:?}");
    }
}

#[test]
fn cleaners_clear_mess_and_take_what_is_left_lying() {
    let (mut test, place) = in_the_inn();
    assert_eq!(cleaners(&test, place), super::staff::CLEANERS);
    let cell = free_cell(&test, place, 5);
    let bag_cell = free_cell(&test, place, 20);
    let folk_now = test.world.populations.3.0.get_mut(&place).expect("folk");
    folk_now.tidy.mess.push(MessMark {
        at: cell,
        kind: MessKind::Spill,
        look: 3,
    });
    let level = test.world.site(place.0).levels.entry(GROUND).or_default();
    let apple = Item::new(crate::ids::new_id(), ItemKind::Kindling);
    crate::ground::drop_at(
        &mut level.ground,
        Size::Medium,
        Spot::middle_of(bag_cell),
        [apple],
    );
    // Well before the two minutes `litter.rs` waits.
    run(&mut test, 60);
    let folk = folk(&test, place);
    assert!(folk.tidy.mess.is_empty(), "{:?}", folk.tidy.mess);
    let level = &test.world.site(place.0).levels[&GROUND];
    assert!(level.ground.0.is_empty(), "{:?}", level.ground.0.keys());
}

#[test]
fn a_cleaner_goes_upstairs_for_a_while_and_comes_back() {
    let (mut test, place) = in_the_inn();
    let now = test.world.action_clock.ticks();
    test.world
        .populations
        .3
        .0
        .get_mut(&place)
        .expect("folk")
        .tidy
        .next_up = now;
    let mut went = false;
    for _ in 0..90 {
        run(&mut test, 1);
        if folk(&test, place).tidy.up.is_some() {
            went = true;
            break;
        }
    }
    assert!(went, "no cleaner went upstairs");
    assert_eq!(cleaners(&test, place), super::staff::CLEANERS - 1);
    let now = test.world.action_clock.ticks();
    let folk_now = test.world.populations.3.0.get_mut(&place).expect("folk");
    if let Some((back, _)) = &mut folk_now.tidy.up {
        *back = now;
    }
    run(&mut test, 2);
    assert!(folk(&test, place).tidy.up.is_none());
    assert_eq!(cleaners(&test, place), super::staff::CLEANERS);
}

#[test]
fn nobody_at_the_inn_walks_into_its_fires_and_things_in_them_are_cleared() {
    let (mut test, place) = in_the_inn();
    crate::sites::burn_standing(&mut [], &mut test.world);
    let fires = test.world.burning.cells[&place].clone();
    assert!(fires.len() > 6, "the kitchen's hearths burn: {fires:?}");
    let level = population(&test, place).level();
    let kitchens = |p: &&shared::furniture::Piece| p.fire_cells().any(|c| fires.contains(&c));
    let hearth = level.furniture().find(kitchens).expect("a lit hearth");
    let bag_cell = hearth.fire_cells().next().expect("its fire");
    let level = test.world.site(place.0).levels.entry(GROUND).or_default();
    let apple = Item::new(crate::ids::new_id(), ItemKind::Kindling);
    let at = Spot::middle_of(bag_cell);
    crate::ground::drop_at(&mut level.ground, Size::Medium, at, [apple]);
    for _ in 0..60 {
        run(&mut test, 1);
        for mob in &population(&test, place).mobs {
            assert!(!fires.contains(&mob.position), "{:?} in a fire", mob.inn);
        }
    }
    let level = &test.world.site(place.0).levels[&GROUND];
    assert!(level.ground.0.is_empty(), "{:?}", level.ground.0.keys());
}
