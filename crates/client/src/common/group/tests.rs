use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::group::Member;
use shared::id::Id;
use shared::mob::EntityLook;

use super::OwnGroup;

/// A member for tests: id `n`, online.
pub(crate) fn member(n: u128, name: &str) -> Member {
    let look = EntityLook {
        id: Id::for_test(n),
        kind: CreatureKind::Human,
        gender: Gender::Neutral,
        name: Some(name.into()),
        appearance: shared::sheet::Appearance::default(),
        feeling: shared::sheet::Feeling::None,
        x: 0,
        y: 0,
        worn: Vec::new(),
        mark: None,
        heading: shared::facing::Heading::SOUTH,
        boss: None,
        rank: None,
        void: false,
        stage: shared::livestock::Stage::Adult,
        light: 0,
        never_trades: false,
        sneaking: false,
        title: None,
        size: None,
        flight: None,
        asleep: false,
        gripping: false,
        companion: None,
        health: shared::mob::HealthSeen::FULL,
    };
    Member {
        id: Id::for_test(n),
        name: name.into(),
        look,
        online: true,
        hirelings: 0,
    }
}

/// The player (1, "Ann") leading Bob (2), with Cid (3) invited, 3 at most.
pub(crate) fn led_group() -> OwnGroup {
    OwnGroup {
        me: Some(Id::for_test(1)),
        leader: Some(Id::for_test(1)),
        members: vec![member(1, "Ann"), member(2, "Bob")],
        invited: vec![(Id::for_test(3), "Cid".into())],
        size: 3,
        ..Default::default()
    }
}

#[test]
fn invites_count_towards_the_limit() {
    let mut group = led_group();
    assert!(group.full());
    group.invited.clear();
    assert!(!group.full());
    assert_eq!(group.count(), 2);
}

#[test]
fn members_hirelings_count_towards_the_limit() {
    let mut group = led_group();
    group.invited.clear();
    group.members[1].hirelings = 1;
    assert_eq!(group.count(), 3);
    assert!(group.full());
}

#[test]
fn not_in_a_group_the_player_may_invite() {
    let mut group = led_group();
    assert!(group.leads());
    group.leader = Some(Id::for_test(2));
    assert!(!group.leads());
    group.end();
    assert!(!group.in_group() && group.leads() && !group.full());
    assert_eq!(group.me, Some(Id::for_test(1)));
}

#[test]
fn members_and_invites_are_found_by_name_as_typed() {
    let group = led_group();
    assert_eq!(
        group.member_named("bob").map(|m| m.id),
        Some(Id::for_test(2))
    );
    assert_eq!(group.invited_named("CID"), Some(Id::for_test(3)));
    assert!(group.member_named("Cid").is_none());
    assert!(group.has(Id::for_test(3)) && !group.has(Id::for_test(4)));
}

#[test]
fn mates_and_companions_are_on_the_players_side_but_not_those_invited() {
    let mut group = led_group();
    group.companions = vec![shared::companion::ShownCompanion {
        look: member(4, "Brindle").look,
        effects: Vec::new(),
    }];
    assert!(group.is_ours(Id::for_test(2)) && group.is_ours(Id::for_test(4)));
    assert!(!group.is_ours(Id::for_test(3)) && !group.is_ours(Id::for_test(5)));
}
