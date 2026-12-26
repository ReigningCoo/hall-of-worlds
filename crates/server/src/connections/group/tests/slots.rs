//! A group's places: its members' hirelings and pending invites take them.

use shared::companion::{CompanionKind, CompanionRefusal};
use shared::creature::CreatureKind;
use shared::group::{GroupAsk, GroupNews, GroupRefusal};
use shared::rng::Seed;

use super::{NAMES, Room};
use crate::ServerWorld;
use crate::companions::{Rolled, give};

impl Room {
    /// Client `n` gains a hireling: whatever the limits, or in a group of
    /// this many at most.
    fn hire(&mut self, n: usize, size: Option<u8>) -> Result<(), CompanionRefusal> {
        let world = ServerWorld::new(shared::world::WorldSeed::new(1));
        let rolled = Rolled::new(CreatureKind::Human, Seed::new(n as u64));
        let given = (rolled, CompanionKind::Hireling, "Tom".to_owned());
        give(&mut self.clients[n], &world, given, size).map(|_| ())
    }
}

#[test]
fn every_members_hirelings_take_places() {
    let mut room = Room::new(4);
    room.hire(0, None).unwrap();
    room.join(0, 1);
    room.hire(1, None).unwrap();
    room.invite(0, NAMES[2]);
    assert_eq!(room.refused(0), vec![GroupRefusal::Full { size: 4 }]);
}

#[test]
fn no_hireling_joins_a_group_filled_by_mates_hirelings_and_invites() {
    let mut room = Room::new(4);
    room.hire(0, None).unwrap();
    room.join(0, 1);
    room.invite(0, NAMES[2]);
    let slots = room.clients[1].others_slots();
    assert_eq!((slots.players, slots.invites, slots.hirelings), (1, 1, 1));
    // One place is their own: none is left, so it is kept at the inn.
    room.hire(1, Some(4)).unwrap();
    assert!(room.clients[1].companions.kept[0].save.at_inn);
}

#[test]
fn two_members_hiring_in_one_tick_share_the_last_place() {
    let mut room = Room::new(3);
    room.join(0, 1);
    room.hire(0, Some(3)).unwrap();
    crate::connections::group::recount(&mut room.clients, 0);
    assert_eq!(room.clients[1].others_slots().hirelings, 1);
    // No tick has passed: theirs is kept at the inn.
    room.hire(1, Some(3)).unwrap();
    assert!(!room.clients[0].companions.kept[0].save.at_inn);
    assert!(room.clients[1].companions.kept[0].save.at_inn);
    // Counted once, not again by the tick.
    room.tick();
    assert_eq!(room.clients[1].others_slots().hirelings, 1);
    // One let go frees its place at once.
    room.clients[0].companions.kept.clear();
    crate::connections::group::recount(&mut room.clients, 0);
    assert_eq!(room.clients[1].others_slots().hirelings, 0);
}

#[test]
fn members_are_told_of_each_others_hirelings() {
    let mut room = Room::new(3);
    room.join(0, 1);
    room.news(1);
    room.hire(0, Some(3)).unwrap();
    room.tick();
    let told = room.news(1).into_iter().rev().find_map(|news| match news {
        GroupNews::Members { members, .. } => Some(members),
        _ => None,
    });
    let hirelings: Vec<u8> = (told.expect("told").iter())
        .map(|member| member.hirelings)
        .collect();
    assert_eq!(hirelings, vec![1, 0]);
    room.news(1);
    room.tick();
    // Nothing new, nothing told.
    let again = room.news(1);
    assert!(!(again.iter()).any(|news| matches!(news, GroupNews::Members { .. })));
}

#[test]
fn someone_whose_hirelings_dont_fit_is_not_let_in() {
    let mut room = Room::new(3);
    room.join(0, 1);
    room.invite(0, NAMES[2]);
    room.hire(2, None).unwrap();
    let by = room.id(0);
    room.news(0);
    room.ask(2, GroupAsk::Answer { by, allow: true });
    let full = GroupRefusal::Full { size: 3 };
    assert_eq!(room.refused(2), vec![full.clone()]);
    assert_eq!(room.refused(0), vec![full]);
    assert_eq!(room.groups.members_of(by).unwrap().len(), 2);
}
