//! How the crystal looks for the gate it is set to: how smeared its planet is
//! and how cracked the crystal, eased when the gate changes while it is looked
//! at.

use bevy::prelude::*;
use shared::dark_gate::{FULL_RECOVERY, GateState};
use shared::protocol::ChosenGate;

use crate::common::{Astrolabe, OwnEndgame};
use crate::hall_view::Ease;

/// How long the smear and the cracks take to change, in seconds.
const CHANGING: f32 = 3.0;

/// What the shader eases (`crystal.wesl`).
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub(super) struct CrystalLook {
    /// The gate shown, if its runes are one's.
    pub(super) place: Option<u32>,
    pub(super) smear: Ease,
    pub(super) cracks: Ease,
    /// Something beyond the Hall answers, in place of any gate.
    pub(super) answers: bool,
}

impl Default for CrystalLook {
    fn default() -> Self {
        Self {
            place: None,
            smear: Ease::still(0.0),
            cracks: Ease::still(0.0),
            answers: false,
        }
    }
}

/// How smeared and how cracked. A broken gate that lets the player through all
/// the same (dark gates work for them) shows its planet clear in a cracked crystal, as the
/// gate itself is burnt stone round good water (owner's decision 28; the
/// crystal Claude's).
pub(super) fn aim(gate: &ChosenGate, past: bool) -> (f32, f32) {
    let broken = match gate.state {
        GateState::Working => 0.0,
        GateState::Dark => 1.0,
        GateState::Recovering { share } => 1.0 - share as f32 / FULL_RECOVERY as f32,
    };
    let clear = match gate.state {
        GateState::Dark => gate.open,
        _ => past,
    };
    (if clear { 0.0 } else { broken }, broken)
}

/// When what the Astrolabe is set to changes: another gate is shown as it is at
/// once, the same one eases.
pub(super) fn follow(
    astrolabe: Res<Astrolabe>,
    own: Res<OwnEndgame>,
    time: Res<Time>,
    mut look: ResMut<CrystalLook>,
) {
    if !astrolabe.is_changed() && !own.is_changed() {
        return;
    }
    if astrolabe.answers {
        look.set_if_neq(CrystalLook {
            answers: true,
            ..default()
        });
        return;
    }
    let Some(gate) = astrolabe.gate else {
        look.set_if_neq(CrystalLook::default());
        return;
    };
    let (smear, cracks) = aim(&gate, own.past);
    let now = time.elapsed_secs_wrapped();
    let next = if look.place == Some(gate.place) {
        CrystalLook {
            place: look.place,
            smear: look.smear.towards(smear, now, CHANGING),
            cracks: look.cracks.towards(cracks, now, CHANGING),
            answers: false,
        }
    } else {
        CrystalLook {
            place: Some(gate.place),
            smear: Ease::still(smear),
            cracks: Ease::still(cracks),
            answers: false,
        }
    };
    look.set_if_neq(next);
}
