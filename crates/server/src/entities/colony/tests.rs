use shared::behaviour::{Caste, Defence, Family, HiveWeights};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::sheet::Feeling;

use super::super::brain::Hives;
use super::super::choice::Wants;
use super::super::tests::{beside_a_mob, the_mob};
use super::super::{Doing, Mob, Spot};
use super::errand::{errand, recruit_reach};
use super::pick::{Colony, FORAGE_RANGE, PLAN_TICKS, SCOUT_RANGE, pick_goal};
use super::*;
use crate::CharacterId;

const BLACK: u8 = 0;
const RED: u8 = 1;

fn weights(breed: u8) -> HiveWeights {
    let def = shared::behaviour::Behaviours::built_in_ref().of(CreatureKind::GiantAnt);
    def.breeds[usize::from(breed)].weights
}

fn colony(breed: u8) -> Colony {
    Colony {
        family: Family(5),
        queen_at: Some((0, 0)),
        weights: weights(breed),
        defence: shared::behaviour::Behaviours::built_in_ref()
            .of(CreatureKind::GiantAnt)
            .breeds[usize::from(breed)]
        .defence,
        alarm: None,
        trail: None,
        intruder: None,
    }
}

#[test]
fn the_breeds_are_as_planned() {
    let def = shared::behaviour::Behaviours::built_in_ref().of(CreatureKind::GiantAnt);
    assert_eq!(def.breeds[usize::from(BLACK)].key, "black");
    assert_eq!(def.breeds[usize::from(BLACK)].defence, Defence::Queen);
    assert_eq!(def.breeds[usize::from(RED)].key, "red");
    assert_eq!(def.breeds[usize::from(RED)].defence, Defence::Member);
}

#[test]
fn a_colony_is_broken_without_its_queen_and_turns_on_intruders_first() {
    let mut black = colony(BLACK);
    black.alarm = Some((4, 4));
    assert_eq!(pick_goal(&black, 0), Goal::Alarm { at: (4, 4) });
    black.intruder = Some((Id::for_test(3), (2, 2)));
    let defend = Goal::Defend {
        against: Id::for_test(3),
        at: (2, 2),
    };
    assert_eq!(pick_goal(&black, 0), defend);
    black.queen_at = None;
    assert_eq!(pick_goal(&black, 0), Goal::Broken);
}

#[test]
fn expansion_follows_the_breeds_weights_and_keeps_a_while() {
    let count = |breed: u8| {
        let mut counts = [0; 3];
        for plan in 0..600 {
            match pick_goal(&colony(breed), plan * PLAN_TICKS) {
                Goal::Expand { toward } => {
                    assert_eq!(toward.0.abs().max(toward.1.abs()), SCOUT_RANGE);
                    counts[0] += 1;
                }
                Goal::Forage { at } => {
                    assert_eq!(at.0.abs().max(at.1.abs()), FORAGE_RANGE);
                    counts[1] += 1;
                }
                Goal::Guard => counts[2] += 1,
                other => panic!("{other:?}"),
            }
        }
        counts
    };
    let (black, red) = (count(BLACK), count(RED));
    assert!(black[1] > red[1], "black forages more: {black:?} {red:?}");
    assert!(red[2] > black[2], "red guards more: {black:?} {red:?}");
    // One goal for a whole stretch, and a scouts' trail to forage along.
    let mut black = colony(BLACK);
    assert_eq!(pick_goal(&black, 5), pick_goal(&black, PLAN_TICKS - 1));
    black.trail = Some((9, -3));
    let foraging = (0..600)
        .map(|plan| pick_goal(&black, plan * PLAN_TICKS))
        .find(|goal| matches!(goal, Goal::Forage { .. }));
    assert_eq!(foraging, Some(Goal::Forage { at: (9, -3) }));
}

#[test]
fn red_alarms_recruit_from_further() {
    assert_eq!(recruit_reach(weights(BLACK).recruitment), 12);
    assert!(recruit_reach(weights(RED).recruitment) > 12);
}

/// A giant ant of `breed` and `caste` in hive 1, at `at`, with no orders yet.
fn ant(one: &Mob, n: u128, at: (i64, i64), (caste, breed): (Caste, u8)) -> Mob {
    let mut mob = one.clone();
    mob.id = Id::for_test(n);
    mob.kind = CreatureKind::GiantAnt;
    mob.put(at);
    mob.home = at;
    mob.doing = Doing::Idle;
    mob.target = None;
    mob.think = Default::default();
    mob.hive = Some(super::super::brain::HiveMember {
        family: Family(1),
        caste,
        breed,
        sting: breed == RED,
    });
    mob
}

fn walker(at: (i64, i64)) -> Spot {
    let character = CharacterId(Id::for_test(99));
    Spot {
        id: Id::for_test(99),
        character: Some(character),
        kind: CreatureKind::Human,
        position: at,
        at: shared::spot::Spot::middle_of(at),
        scent: 100,
        member: None,
        flight: None,
        sneaking: false,
    }
}

/// A colony of `breed`: its queen in a corner, a soldier by her, a worker
/// and a scout in the far corner where someone walks past.
fn colony_of(one: &Mob, breed: u8) -> Vec<Mob> {
    vec![
        ant(one, 1, (-5, -5), (Caste::Queen, breed)),
        ant(one, 2, (-4, -5), (Caste::Soldier, breed)),
        ant(one, 3, (4, 4), (Caste::Worker, breed)),
        ant(one, 4, (3, 4), (Caste::Scout, breed)),
    ]
}

fn told(mobs: &mut [Mob], hives: &mut Hives, by: &Spot, tick: u64) {
    told_among(mobs, hives, std::slice::from_ref(by), tick);
}

fn told_among(mobs: &mut [Mob], hives: &mut Hives, creatures: &[Spot], tick: u64) {
    let level = super::super::cornered::tests::open_floor();
    let mut due = std::collections::BTreeSet::new();
    let sensed = (
        &level,
        creatures,
        shared::behaviour::Behaviours::built_in_ref(),
        &super::super::brain::Brains::default(),
    );
    super::super::brain::think_hives(mobs, hives, &mut due, sensed, tick);
}

#[test]
fn a_black_colony_lets_a_passer_by_be_and_a_red_one_swarms_them() {
    let test = beside_a_mob(CreatureKind::Wolf, 4);
    let one = the_mob(&test);
    let by = walker((5, 3));
    // Black: someone by a worker far from the queen is no intruder; the
    // worker steps away, the soldier lets them be.
    let mut black = colony_of(&one, BLACK);
    let mut hives = Hives::default();
    told(&mut black, &mut hives, &by, 10);
    let orders = black[2].think.orders.expect("told its orders");
    assert!(!matches!(orders.goal, Goal::Defend { .. }), "{orders:?}");
    let feeling = black[2].feeling_towards(&by);
    assert_ne!(feeling, Feeling::Friendly);
    assert_eq!(colony_wants(&black[2], &by, feeling), Some(Wants::KeepAway));
    assert_eq!(colony_wants(&black[1], &by, feeling), Some(Wants::Nothing));
    assert!(flees_harm(&black[2]) && !flees_harm(&black[1]));
    // Red: the colony turns on them, workers, scouts and soldiers alike.
    let mut red = colony_of(&one, RED);
    let mut hives = Hives::default();
    told(&mut red, &mut hives, &by, 10);
    let orders = red[2].think.orders.unwrap();
    assert_eq!(
        orders.goal,
        Goal::Defend {
            against: by.id,
            at: by.position
        }
    );
    for member in &red[1..] {
        assert_eq!(colony_wants(member, &by, feeling), Some(Wants::Attack));
        assert!(expendable(member) && !flees_harm(member));
    }
    // Its alarm recruits the soldier, who goes to look.
    assert!(matches!(red[1].doing, Doing::Investigating { at, .. } if at == by.position));
}

#[test]
fn a_black_colony_defends_its_queen() {
    let test = beside_a_mob(CreatureKind::Wolf, 4);
    let one = the_mob(&test);
    let by = walker((-2, -4));
    let mut black = colony_of(&one, BLACK);
    let mut hives = Hives::default();
    told(&mut black, &mut hives, &by, 10);
    let orders = black[1].think.orders.unwrap();
    assert!(matches!(orders.goal, Goal::Defend { against, .. } if against == by.id));
    let feeling = black[1].feeling_towards(&by);
    assert_eq!(colony_wants(&black[1], &by, feeling), Some(Wants::Attack));
    assert_eq!(colony_wants(&black[0], &by, feeling), Some(Wants::Attack));
    // Its workers still only get away.
    assert_eq!(
        colony_wants(&black[2], &walker((5, 4)), feeling),
        Some(Wants::KeepAway)
    );
}

#[test]
fn killing_the_queen_breaks_the_colony() {
    let test = beside_a_mob(CreatureKind::Wolf, 4);
    let one = the_mob(&test);
    let by = walker((5, 3));
    for (breed, fights_on) in [(BLACK, false), (RED, true)] {
        let mut ants = colony_of(&one, breed);
        ants.remove(0);
        let mut hives = Hives::default();
        told(&mut ants, &mut hives, &by, 10);
        let orders = ants[0].think.orders.unwrap();
        assert_eq!(orders.goal, Goal::Broken);
        for member in &ants {
            let feeling = member.feeling_towards(&by);
            let wants = colony_wants(member, &by, feeling).unwrap();
            assert_eq!(wants == Wants::Attack, fights_on, "{breed} {wants:?}");
            assert!(!expendable(member));
            assert_eq!(flees_harm(member), !fights_on);
        }
    }
}

#[test]
fn workers_forage_and_scouts_range_out_at_rest() {
    let test = beside_a_mob(CreatureKind::Wolf, 4);
    let one = the_mob(&test);
    let mut worker = ant(&one, 3, (0, 0), (Caste::Worker, BLACK));
    let orders = Orders {
        goal: Goal::Forage { at: (8, 0) },
        weights: weights(BLACK),
        defence: Defence::Queen,
        queen_at: Some((-5, -5)),
        alarm: None,
    };
    let set_out = (0..2000).any(|tick| errand(&mut worker, &orders, tick));
    assert!(set_out);
    assert!(matches!(worker.doing, Doing::Investigating { at, .. }
        if (at.0 - 8).abs() <= 2 && at.1.abs() <= 2));
    // A scout has nothing to do while the colony forages.
    let mut scout = ant(&one, 4, (0, 0), (Caste::Scout, BLACK));
    assert!(!(0..2000).any(|tick| errand(&mut scout, &orders, tick)));
    let expand = Orders {
        goal: Goal::Expand { toward: (0, 18) },
        ..orders
    };
    assert!((0..2000).any(|tick| errand(&mut scout, &expand, tick)));
}

#[test]
fn members_are_told_their_orders_by_the_hive_think() {
    let test = beside_a_mob(CreatureKind::Wolf, 4);
    let one = the_mob(&test);
    let mut ants = colony_of(&one, BLACK);
    let mut hives = Hives::default();
    told_among(&mut ants, &mut hives, &[], 0);
    assert!(ants.iter().all(|mob| mob.think.orders.is_some()));
    assert!(describe(&ants[0]).unwrap().contains("queen lives"));
}
