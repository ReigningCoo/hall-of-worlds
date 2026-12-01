use shared::door::Swing;
use shared::inn::{self, spots};
use shared::protocol::ClientMessage;
use std::collections::BTreeSet;

use super::super::tests::into_the_inn;
use super::{Aim, InnRole, SECOND};
use crate::connections::tests::TestClient;
use crate::entities::{Doing, Mob, Population};
use crate::storage::SiteId;

/// In an instance of the inn, the player out of the way in the kitchen's
/// empty corner: the client and its ground floor.
pub(super) fn in_the_inn() -> (TestClient, (SiteId, u32)) {
    let (mut test, _) = into_the_inn();
    let corner = (spots::STAIR_DOWN_CORNER.x, spots::STAIR_DOWN_CORNER.y);
    test.send(&[ClientMessage::DevTeleport {
        x: corner.0,
        y: corner.1,
    }]);
    let place = *(test.world.populations.0.keys())
        .find(|(site, index)| matches!(site, SiteId::InnInstance(_)) && *index == inn::GROUND)
        .expect("the instance's ground floor is in use");
    (test, place)
}

pub(super) fn population(test: &TestClient, place: (SiteId, u32)) -> &Population {
    &test.world.populations.0[&place]
}

fn patrons(test: &TestClient, place: (SiteId, u32)) -> Vec<&Mob> {
    let mobs = population(test, place).mobs.iter();
    mobs.filter(|mob| mob.inn.is_some_and(InnRole::is_patron))
        .collect()
}

/// Lets `seconds` go by, mobs and folk acting.
pub(super) fn run(test: &mut TestClient, seconds: u64) {
    for _ in 0..seconds * SECOND {
        tick(test);
    }
}

pub(super) fn tick(test: &mut TestClient) {
    test.world.action_clock.advance(1);
    crate::entities::run_mobs(std::slice::from_mut(&mut test.client), &mut test.world);
}

fn target() -> usize {
    inn::seats().len() * 7 / 10
}

/// No two patrons on one seat, nor going to one.
fn no_seat_holds_two(patrons: &[&Mob]) {
    let seats: Vec<usize> = patrons.iter().filter_map(|mob| mob.inn?.seat()).collect();
    let distinct: BTreeSet<usize> = seats.iter().copied().collect();
    assert_eq!(distinct.len(), seats.len());
}

#[test]
fn an_instance_opens_with_seven_patrons_to_ten_seats_all_seated() {
    let (test, place) = in_the_inn();
    let patrons = patrons(&test, place);
    assert_eq!(patrons.len(), target());
    let seats = inn::seats();
    for patron in &patrons {
        let seat = patron.inn.and_then(InnRole::seated_on).expect("seated");
        assert_eq!(patron.position, seats[seat].at);
        assert_eq!(patron.doing, Doing::Idle);
    }
    no_seat_holds_two(&patrons);
    // Every playable kind, and nobody kept with the site.
    let kinds: BTreeSet<_> = patrons.iter().map(|mob| mob.kind).collect();
    assert!(kinds.len() >= 8, "{kinds:?}");
    assert!(patrons.iter().all(|mob| !mob.is_kept() && mob.peaceful()));
}

#[test]
fn upstairs_has_no_patrons() {
    let (mut test, _) = in_the_inn();
    let visit = test.client.visit.as_mut().expect("in the inn");
    visit.position = shared::spot::Spot::middle_of(spots::STAIRS);
    test.send(&[ClientMessage::Up]);
    let upstairs = (test.world.populations.0.iter())
        .find(|((site, index), _)| site.is_inn() && *index == inn::UPSTAIRS);
    if let Some((_, population)) = upstairs {
        assert!(population.mobs.iter().all(|mob| mob.inn.is_none()));
    }
}

#[test]
fn patrons_come_go_and_move_about_keeping_near_their_count() {
    let (mut test, place) = in_the_inn();
    let first: BTreeSet<_> = patrons(&test, place).iter().map(|mob| mob.id).collect();
    let mut moved = false;
    for _ in 0..8 {
        run(&mut test, 30);
        let now = patrons(&test, place);
        no_seat_holds_two(&now);
        let upstairs = test.world.populations.3.0[&place].upstairs.len();
        let count = now.len() + upstairs;
        assert!(count.abs_diff(target()) <= 2, "{count} patrons");
        moved |= (now.iter()).any(|mob| {
            matches!(
                mob.inn,
                Some(InnRole::Patron {
                    aim: Aim::Seat(_),
                    seated: false
                })
            )
        });
    }
    let now: BTreeSet<_> = patrons(&test, place).iter().map(|mob| mob.id).collect();
    let upstairs = &test.world.populations.3.0[&place].upstairs;
    let up: BTreeSet<_> = upstairs.iter().map(|(_, mob)| mob.id).collect();
    assert!(now.difference(&first).count() > 0, "nobody came in");
    assert!(
        first.difference(&now).any(|id| !up.contains(id)) || !up.is_empty(),
        "nobody left"
    );
    assert!(moved || test.world.populations.3.0[&place].made > target() as u32);
}

#[test]
fn the_entrance_door_is_closed_again_behind_those_coming_and_going() {
    let (mut test, place) = in_the_inn();
    let mut opened = false;
    let (x, y) = spots::ENTRANCE;
    // The door is opened and shut again within a second or so: every tick.
    for _ in 0..12 * 60 * SECOND {
        tick(&mut test);
        let swing = population(&test, place).level().swing(x, y);
        opened |= matches!(swing, Some(Swing::Open(_)));
        let in_it = population(&test, place)
            .mobs
            .iter()
            .any(|mob| mob.position == (x, y));
        if opened && !in_it && swing == Some(Swing::Closed) {
            return;
        }
    }
    panic!(
        "the entrance door was {} and not closed again",
        if opened { "opened" } else { "never opened" }
    );
}

/// Patrons are shown neutral (a blue circle), the staff and the innkeeper
/// friendly (green).
#[test]
fn patrons_are_neutral_and_the_staff_friendly() {
    use shared::sheet::Feeling;
    let (test, place) = in_the_inn();
    let kind = test.client.inventory.creature;
    let character = test.client.character_id.as_ref();
    let mut seen = (0, 0);
    for mob in &population(&test, place).mobs {
        let shown = mob.feeling_shown(kind, character);
        match mob.inn.expect("only the inn's folk") {
            InnRole::Patron { .. } => {
                assert_eq!(shown, Feeling::Neutral);
                seen.0 += 1;
            }
            _ => {
                assert_eq!(shown, Feeling::Friendly);
                seen.1 += 1;
            }
        }
    }
    assert!(seen.0 > 0 && seen.1 > 0, "{seen:?}");
}
