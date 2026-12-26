//! A mob's choice, in place of the separate rules it had: about those it sees
//! each tick (`choose`), and about whoever has just harmed it (`after_harm`).

use shared::behaviour::{BehaviourDef, Behaviours, ROUSED_WITHIN};
use shared::dungeon::Level;
use shared::grimoire::Grimoire;
use shared::sheet::Feeling;

use super::super::alert::in_view;
use super::super::brain::Judged;
use super::super::colony::{expendable, flees_harm};
use super::super::desire::{Lying, take_option, urgent_option};
use super::super::harmed::Harmer;
use super::super::timid::is_timid;
use super::super::{Doing, FRIENDLY_GAP, Mob, SETTLING_STEPS, Spot};
use super::fire::near_fire;
use super::score::{Mind, flights, pick, score};
use super::seen::{Other, Seen, Wants, friends_seen};
use super::{Choice, Scores};
use crate::combat::health_left;

/// The share of its Health a mob has lost, 0 to 100.
pub(in super::super) fn hurt(mob: &Mob, tick: u64) -> i32 {
    let left = i32::from(health_left(&mob.vitals, mob.limits(), tick));
    (1000 - left).clamp(0, 1000) / 10
}

/// What `mob` does now about the players and other mobs it sees (`spots`) and
/// the bags it wants that it sees (`lying`, `desire.rs`), if it should stop
/// what it is doing, and its scores. One going after someone, following them
/// or keeping away only changes its mind to flee, or to go for a potion it
/// needs at once (`urgent_option`). `others` are its level's mobs as they
/// stood at the start of the tick, `fires` the open fires there; `brain` its
/// trained brain's scores, used in place of the hand-written ones.
pub(in super::super) fn choose(
    mob: &Mob,
    level: &Level,
    spots: &[Spot],
    (others, fires, lying): (&[Other], &[(i64, i64)], &[Lying]),
    (behaviours, grimoire, brain): (&Behaviours, &Grimoire, Option<&Judged>),
    tick: u64,
) -> (Option<Doing>, Scores) {
    // Only what is in its cone: sneaking up behind works. Roosting, only
    // someone close rouses it (`roost.rs`).
    let roosting = mob.roosting();
    let seen: Vec<Seen> = (spots.iter())
        .filter(|spot| in_view(mob, level, spot))
        .map(|spot| Seen::of(mob, spot, near_fire(fires, spot.position)))
        .filter(|one| !roosting || one.apart <= ROUSED_WITHIN)
        .collect();
    let def = behaviours.of(mob.kind);
    let enemy = seen.iter().any(|one| one.enemy);
    let pressed = seen.iter().any(|one| one.enemy && one.apart <= 1);
    let fight = (enemy, pressed);
    if let Some(urgent) = urgent_option(mob, level, lying, (def, grimoire), fight, tick) {
        return grab(mob, urgent, tick);
    }
    let take = (!roosting && !mob.asleep())
        .then(|| take_option(mob, level, (lying, fires), (def, grimoire), tick))
        .flatten();
    if seen.is_empty() && take.is_none() {
        return (None, Scores::default());
    }
    let friends = match seen.iter().any(|one| one.enemy) {
        true => friends_seen(mob, level, others, behaviours),
        false => 0,
    };
    let (mut options, fear) = score(&mind(mob, def, friends, tick), &seen);
    // Not someone it just found no way to (`think::out_of_reach`).
    options.retain(|option| {
        let after = matches!(option.choice, Choice::Attack(_) | Choice::Approach(_));
        !(after && (option.choice.who()).is_some_and(|who| mob.think.out_of_reach(who, tick)))
    });
    // A hireling's script: its leash to its owner, flanking (PR 12).
    mob.script_options(spots, others, &mut options);
    options.extend(take);
    // A trained brain moves the hand-written scores, may weigh getting away
    // from any enemy, and rules out what it moves below 0.
    if let Some(brain) = brain {
        flights(&seen, &mut options);
        brain.adjust(&mut options);
    }
    let current = Choice::of(&mob.doing);
    let chosen = pick(&options, current);
    let scores = Scores {
        options,
        fear,
        chosen,
    };
    // A companion only keeping near its owner is free to fight.
    let busy = matches!(
        mob.doing,
        Doing::Going { .. }
            | Doing::Following { .. }
            | Doing::Fleeing { .. }
            | Doing::Breakout { .. }
    ) && !mob.following_owner();
    let doing = chosen.and_then(|choice| {
        if busy && !(matches!(choice, Choice::Flee(_)) && current != Some(choice)) {
            return None;
        }
        let Some(who) = choice.who() else {
            // Going for a bag: carrying on if it already is.
            return (current != Some(choice)).then(|| choice.doing(mob.position, tick));
        };
        let at = seen.iter().find(|one| one.id == who)?.position;
        Some(choice.doing(at, tick))
    });
    (doing, scores)
}

/// Going for a potion to drink now (`urgent`), whatever else it was doing.
fn grab(mob: &Mob, urgent: super::Scored, tick: u64) -> (Option<Doing>, Scores) {
    let current = Choice::of(&mob.doing);
    let doing = (current != Some(urgent.choice)).then(|| urgent.choice.doing(mob.position, tick));
    let scores = Scores {
        options: vec![urgent],
        fear: 0,
        chosen: Some(urgent.choice),
    };
    (doing, scores)
}

fn mind(mob: &Mob, def: &BehaviourDef, friends: i32, tick: u64) -> Mind {
    // A hive's expendable members know no fear (`colony::expendable`).
    if expendable(mob) {
        let mut drives = def.drives;
        drives.courage = 100;
        return Mind {
            drives,
            hurt: 0,
            friends: friends.max(FEARLESS),
            fears_fire: def.fears_fire,
        };
    }
    let mut drives = def.drives;
    // A hireling's morale moves its courage (companions plan PR 11).
    drives.courage = mob.courage(drives.courage);
    Mind {
        drives,
        // Shaken from being knocked out, it fears being hurt twice as much.
        hurt: mob.shaken_hurt(hurt(mob, tick)),
        friends,
        fears_fire: def.fears_fire,
    }
}

/// So many friends no number of enemies outnumbers an expendable member.
const FEARLESS: i32 = 100;

/// What a mob does once harmed by `by`, by how it now stands with them
/// (`feeling`), and its scores: a timid one keeps away; an unfriendly one goes
/// for them, unless its morale has it flee; one only cooled to neutral stops
/// coming over but doesn't fight back. `friends`: its band and allies in sight.
/// `None` to carry on.
pub(in super::super) fn after_harm(
    mob: &Mob,
    by: &Harmer,
    feeling: Feeling,
    (def, friends): (&BehaviourDef, i32),
    tick: u64,
) -> (Option<Doing>, Scores) {
    let current = Choice::of(&mob.doing);
    if is_timid(mob) || flees_harm(mob) {
        let flee = Choice::Flee(by.id);
        let scores = Scores {
            chosen: Some(flee),
            ..Scores::default()
        };
        let fleeing = matches!(mob.doing,
            Doing::Fleeing { from, .. } | Doing::Breakout { from, .. } if from == by.id);
        return ((!fleeing).then(|| flee.doing(by.position, tick)), scores);
    }
    let enemy = feeling == Feeling::Unfriendly;
    let seen = [Seen {
        id: by.id,
        position: by.position,
        wants: if enemy { Wants::Attack } else { Wants::Nothing },
        enemy,
        apart: 0,
        near_fire: false,
    }];
    let (options, fear) = score(&mind(mob, def, friends, tick), &seen);
    let chosen = pick(&options, current);
    let doing = match (chosen, mob.doing) {
        (Some(choice), _) if Some(choice) == current => None,
        (Some(choice), _) => Some(choice.doing(by.position, tick)),
        (None, Doing::Going { after, gap, .. }) if after == by.id && gap == FRIENDLY_GAP => {
            Some(Doing::Settling {
                steps_left: SETTLING_STEPS,
            })
        }
        (None, _) => None,
    };
    let scores = Scores {
        options,
        fear,
        chosen,
    };
    (doing, scores)
}
