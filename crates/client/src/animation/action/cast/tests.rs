use shared::spell::{Beat, Effect, Where};

use super::gather::gathered;
use super::key::Key;
use super::moves::{Gather, Release, moves};
use super::release::{held_seconds, release_seconds, released};
use super::spell_cast::SpellCast;
use super::timing::{key_at, weight};

/// Whether two keys are the same but for rounding.
fn close(a: Key, b: Key) -> bool {
    let hands = |a: super::key::Hand, b: super::key::Hand| {
        [
            a.pitch - b.pitch,
            a.out - b.out,
            a.elbow - b.elbow,
            a.wrist - b.wrist,
        ]
    };
    let mut gaps = hands(a.main, b.main).to_vec();
    gaps.extend(hands(a.other, b.other));
    gaps.extend([
        a.twist - b.twist,
        a.lean - b.lean,
        a.reach - b.reach,
        a.stamp - b.stamp,
    ]);
    gaps.iter().all(|gap| gap.abs() < 1e-4)
}

fn fire_missile_then_heal_beam() -> Vec<Beat> {
    vec![
        Beat::Send(Where::Missile),
        Beat::Flourish(Some(Effect::Fire)),
        Beat::Send(Where::Beam),
        Beat::Flourish(Some(Effect::Heal)),
    ]
}

#[test]
fn a_where_gathers_the_effect_it_carries_and_lands_with_it() {
    let moves = moves(&fire_missile_then_heal_beam());
    assert_eq!(moves.len(), 2);
    assert_eq!(moves[0].gather, Gather::Fire);
    assert_eq!(moves[0].release, Release::Send(Where::Missile));
    assert_eq!(moves[0].beats, vec![0, 1]);
    assert_eq!(moves[1].gather, Gather::Palms);
    assert!(!moves[1].chained);
}

#[test]
fn merged_wheres_chain_and_effects_on_oneself_are_finished_flourishes() {
    let moves = moves(&[
        Beat::Send(Where::Touch),
        Beat::Send(Where::Surround),
        Beat::Flourish(Some(Effect::Earth)),
        Beat::Flourish(Some(Effect::Void)),
    ]);
    assert_eq!(moves.len(), 3);
    assert_eq!(moves[0].gather, Gather::Earth);
    assert!(moves[1].chained);
    assert_eq!(moves[1].gather, Gather::Earth);
    assert_eq!(moves[2].release, Release::Finish(Gather::Void));
    let alone = super::moves::moves(&[Beat::Flourish(Some(Effect::Heal))]);
    assert_eq!(alone[0].release, Release::Finish(Gather::Palms));
}

#[test]
fn chained_wheres_resolved_together_are_each_seen() {
    let mut cast = SpellCast::new(
        &[
            Beat::Send(Where::Touch),
            Beat::Send(Where::Point),
            Beat::Flourish(None),
        ],
        0.0,
    );
    cast.tell(0, 1.0);
    cast.tell(1, 1.0);
    cast.tell(2, 1.0);
    let times = cast.released();
    assert_eq!(times[0], Some(1.0));
    assert!(times[1].expect("told") > 1.0 + release_seconds(Release::Send(Where::Touch)));
}

#[test]
fn a_cast_gathers_then_sends_each_step_and_eases_out_once_over() {
    let mut cast = SpellCast::new(&fire_missile_then_heal_beam(), 0.0);
    let times = cast.released();
    // Winding up: the first where's flourish, easing in.
    assert!(close(
        key_at(&cast, &times, 2, 0.3),
        gathered(Gather::Fire, 0.3)
    ));
    assert!(weight(&cast, &times, Some(0.5), 0.25).expect("shows") < 1.0);
    cast.tell(0, 0.5);
    cast.tell(1, 0.5);
    let times = cast.released();
    let thrown = released(Release::Send(Where::Missile));
    assert!(close(key_at(&cast, &times, 2, 0.5 + 0.3), thrown));
    // Then turning to gather the beam's heal before it resolves.
    let missile = Release::Send(Where::Missile);
    let turned = 0.5 + release_seconds(missile) + held_seconds(missile) + 1.0;
    assert!(close(
        key_at(&cast, &times, 2, turned),
        gathered(Gather::Palms, 1.0)
    ));
    cast.tell(2, 3.0);
    cast.tell(3, 3.0);
    cast.end(3.0);
    let times = cast.released();
    let beam = Release::Send(Where::Beam);
    let settled = 3.0 + release_seconds(beam) + held_seconds(beam);
    assert_eq!(weight(&cast, &times, Some(0.5), settled), Some(1.0));
    assert_eq!(weight(&cast, &times, Some(0.5), settled + 1.0), None);
}

#[test]
fn a_cast_nobody_finishes_telling_of_fades_out() {
    let cast = SpellCast::new(&fire_missile_then_heal_beam(), 0.0);
    let times = cast.released();
    assert!(weight(&cast, &times, None, 3.0).is_some());
    assert_eq!(weight(&cast, &times, None, 30.0), None);
}
