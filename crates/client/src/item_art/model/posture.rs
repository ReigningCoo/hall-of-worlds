//! How each people stands and walks: only for looks, as nothing here moves where a
//! creature is or how far it reaches.

use shared::body::{Layout, People};

use crate::common::rig::Posture;

/// This body's, a taur's its upper body's.
pub(super) fn posture_of(layout: &Layout) -> Posture {
    let straight = Posture {
        head_up: 1.0,
        ..Posture::default()
    };
    match layout.parts.people {
        People::Human | People::Halfling | People::Elf => straight,
        // Arms held off a chest too broad for them to hang by.
        People::Dwarf => Posture {
            arms_out: 0.08,
            elbows: 0.22,
            ..straight
        },
        // Slouching forwards from the shoulders, ready for a fight.
        People::Orc => Posture {
            lean: 0.17,
            head_up: 0.8,
            knees: 0.12,
            arms_out: 0.12,
            arms_forward: 0.0,
            elbows: 0.26,
        },
        // Bent double, hands before it, looking up from under its brows.
        People::Goblin => Posture {
            lean: 0.36,
            head_up: 0.95,
            knees: 0.32,
            arms_out: 0.12,
            arms_forward: 0.02,
            elbows: 0.5,
        },
        People::Giant => Posture {
            lean: 0.07,
            head_up: 0.6,
            arms_out: 0.08,
            elbows: 0.16,
            ..straight
        },
    }
}
