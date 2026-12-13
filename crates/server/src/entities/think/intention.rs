//! `Intention`: the brains' words for what a mob means to do, mid-sized so
//! tactics can come of putting them together. Today's choices and turns are
//! named in them; the brains (PR 9) will choose among them.

use shared::grimoire::Role;

use super::super::choice::Choice;
use super::super::{ATTACK_GAP, Doing};

/// Something a mob means to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Intention {
    /// Come up to someone, friendly.
    Approach,
    /// Go round an enemy, keeping its distance, looking for an opening.
    #[expect(
        dead_code,
        reason = "for the brains (PR 9): nothing hand-written does it"
    )]
    Circle,
    /// Keep an enemy at a distance to shoot or cast from.
    KeepRange,
    /// Step back from one too near.
    BackOff,
    /// Go back to its band or herd, or its home.
    Gather,
    /// Keep level with someone without closing in (guarding its home's edge).
    Shadow,
    /// Get away from an enemy.
    Retreat,
    /// Go at an enemy to fight.
    Charge,
    /// Fight its way out of a corner.
    BreakOut,
    /// Cast a spell for this role.
    Cast(Role),
    /// Drink a potion it carries.
    Drink,
    /// Go for something lying on the ground.
    Take,
    /// Change what it holds (an archer's sidearm and back).
    SwapWeapon,
}

impl Intention {
    /// What a mob `doing` this means, if anything: at rest, eating or
    /// looking into a noise is none of them.
    pub(crate) fn of_doing(doing: &Doing) -> Option<Self> {
        Some(match *doing {
            Doing::Going { gap, .. } if gap == ATTACK_GAP => Self::Charge,
            Doing::Going { .. } => Self::Approach,
            Doing::Following { .. } | Doing::Tracking { .. } => Self::Charge,
            Doing::Guarding { .. } => Self::Shadow,
            Doing::Fleeing { .. } => Self::Retreat,
            Doing::Breakout { .. } => Self::BreakOut,
            Doing::Taking { .. } => Self::Take,
            Doing::Shying { .. } => Self::BackOff,
            Doing::Settling { .. } | Doing::GoingHome { .. } => Self::Gather,
            Doing::Idle | Doing::Eating { .. } | Doing::Investigating { .. } => return None,
        })
    }

    /// What choosing `choice` means: a cast's role is known only in its turn.
    pub(crate) fn of_choice(choice: Choice) -> Option<Self> {
        match choice {
            Choice::Attack(_) => Some(Self::Charge),
            Choice::Approach(_) => Some(Self::Approach),
            Choice::Guard(_) => Some(Self::Shadow),
            Choice::Flee(_) => Some(Self::Retreat),
            Choice::Take(_) => Some(Self::Take),
            Choice::Drink(_) => Some(Self::Drink),
            Choice::Cast { .. } => None,
        }
    }

    /// What it is called in Inspect.
    pub(crate) fn name(self) -> String {
        let name = match self {
            Self::Approach => "Approach",
            Self::Circle => "Circle",
            Self::KeepRange => "Keep range",
            Self::BackOff => "Back off",
            Self::Gather => "Gather",
            Self::Shadow => "Shadow",
            Self::Retreat => "Retreat",
            Self::Charge => "Charge",
            Self::BreakOut => "Break out",
            Self::Cast(role) => return format!("Cast ({role:?})"),
            Self::Drink => "Drink",
            Self::Take => "Take",
            Self::SwapWeapon => "Swap weapon",
        };
        name.into()
    }
}
