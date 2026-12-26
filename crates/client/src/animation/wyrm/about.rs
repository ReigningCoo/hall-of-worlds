//! What a wyrm is about, eased from frame to frame: how far it has set off, reared, and
//! wound itself round someone, and the blow it is at.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::combat::Natural;
use shared::creature::CreatureKind;

use super::super::action::moment;
use super::super::stride::Walker;
use crate::common::Acting;

/// Seconds to stretch out as it sets off or draw up as it stops, to rear or sink down,
/// and to throw its coils round someone or let them go.
const SETS_OFF: f32 = 1.1;
const REARS: f32 = 0.7;
const WINDS: f32 = 0.45;
const LETS_GO: f32 = 1.0;
/// Seconds it stays reared after a blow given or taken.
const FIGHTS_ON: f32 = 6.0;
/// How far ahead of its middle it winds round nobody, in millimetres.
const AHEAD: f32 = 2050.0;
/// Radians a second of its squeezing.
const SQUEEZES: f32 = 2.4;

/// Kept on its `Walker`.
#[derive(Clone, Copy, Debug)]
pub(in crate::animation) struct State {
    /// How far it is stretched out going rather than lying drawn up: 0 to 1.
    pub going: f32,
    /// How far its forebody is reared, and how far it is wound round someone: 0 to 1.
    pub roused: f32,
    /// Seconds more it stays reared.
    fighting: f32,
    pub held: f32,
    /// A bite: how much of it shows, and from drawn back (0) to struck (1).
    pub bite: (f32, f32),
    /// How tight it squeezes now, -1 to 1.
    pub breath: f32,
    /// Where whoever it winds round stands, from its middle, in its own millimetres.
    pub prey: Vec3,
}

impl Default for State {
    fn default() -> Self {
        Self {
            going: 0.0,
            roused: 0.0,
            fighting: 0.0,
            held: 0.0,
            bite: (0.0, 0.0),
            breath: 0.0,
            prey: Vec3::Z * AHEAD,
        }
    }
}

/// What it is about this frame.
pub(in crate::animation) struct About<'a> {
    pub acting: Option<&'a Acting>,
    /// It has just been harmed.
    pub harmed: bool,
    pub gripping: bool,
    /// Who stands before it (`before`).
    pub prey: Option<Vec3>,
    pub seconds: f32,
    pub now: f32,
    /// Its blow held at a moment for a picture (`Frozen::act`).
    pub act: Option<f32>,
    /// Reduce Motion.
    pub still: bool,
}

fn eased(from: f32, on: bool, step: f32) -> f32 {
    let to = f32::from(u8::from(on));
    from + (to - from).clamp(-step, step)
}

/// Moves its state on for the frame; its blows are its own, not `action`'s.
pub(in crate::animation) fn takes(walker: &mut Walker, about: &About) {
    let acting = about
        .acting
        .filter(|acting| acting.ability == Ability::Attack);
    let blow = acting.and_then(|acting| {
        let at = about.act.map_or(about.now, |act| acting.started + act);
        let natural = CreatureKind::Wyrm.natural_attack(u64::from(acting.nth));
        Some((natural, moment(acting, at)?))
    });
    let coils = blow.filter(|(natural, _)| *natural == Natural::Coils);
    let throws = coils.is_some_and(|(_, at)| at.stroke > 0.0 && at.back < 1.0);
    let moving = walker.moving > 0.5;
    let state = &mut walker.wyrm;
    state.going = eased(state.going, moving, about.seconds / SETS_OFF);
    state.fighting = match about.harmed || about.gripping || blow.is_some() {
        true => FIGHTS_ON,
        false => (state.fighting - about.seconds).max(0.0),
    };
    state.roused = eased(state.roused, state.fighting > 0.0, about.seconds / REARS);
    let round = about.gripping || throws;
    if let (Some(prey), true) = (about.prey, round) {
        state.prey = prey;
    }
    let takes = if round { WINDS } else { LETS_GO };
    state.held = eased(state.held, round, about.seconds / takes);
    state.bite = match blow {
        Some((natural, at)) if natural != Natural::Coils => (at.weight, at.stroke),
        // Drawn back before it throws its coils.
        Some((_, at)) => (at.weight * (1.0 - at.stroke), 0.0),
        None => (0.0, 0.0),
    };
    state.breath = match about.still {
        true => 0.0,
        false => (about.now * SQUEEZES + walker.seed).sin(),
    };
}
