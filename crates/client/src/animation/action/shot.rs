//! How a Ranged Attack is acted out (animation plan PR 4): by what is held
//! (`common::Wield`'s ranged family, a weapon made to be thrown, a dart from a
//! shield's hollow), and with which hand.

use shared::body::Side;
use shared::ranged::Family;

use crate::animation::gait::Body;
use crate::common::wield::{Held, Wield};

/// A way of shooting or throwing, as seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::animation) enum Shot {
    /// A bow held out and drawn to the face, loosed, an arrow fetched from
    /// over the shoulder.
    Bow,
    /// A crossbow raised to the cheek and aimed, spanned leaning over it.
    Crossbow,
    /// A blowgun's tube raised to the mouth.
    Blowgun,
    /// Thrown overhand from behind the head: darts, javelins, clubs and
    /// knives, a spear-thrower's dart.
    Overhand,
    /// Flung flat from the side: throwing sticks and boomerangs.
    Sidearm,
    /// Whirled over the head and let go: slings, bolas, lassos.
    Whirl,
    /// Swung from low at one side with both hands and cast wide: nets.
    Net,
}

impl Shot {
    /// A ranged weapon's way, by its family.
    pub fn of(family: Family) -> Self {
        match family {
            Family::Bow => Self::Bow,
            Family::Crossbow => Self::Crossbow,
            Family::Blowgun => Self::Blowgun,
            Family::Sling | Family::Bolas | Family::Lasso => Self::Whirl,
            Family::Club | Family::Boomerang => Self::Sidearm,
            Family::Net => Self::Net,
            Family::Dart | Family::SpearThrower => Self::Overhand,
        }
    }
}

/// A shot with the hand that holds (and for a bow holds out) what is shot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::animation) struct Aimed {
    pub shot: Shot,
    pub side: Side,
}

/// How this body holding these shoots: a ranged weapon first, else a weapon
/// thrown from its hand, else a dart from the hand without the shield; `None`
/// without arms (beasts don't shoot).
pub(in crate::animation) fn shot_of(held: &[Wield], body: &Body) -> Option<Aimed> {
    if body.arms.is_empty() {
        return None;
    }
    let ranged = held.iter().find_map(|wield| match wield.held {
        Held::Ranged(family) => Some(Aimed {
            shot: Shot::of(family),
            side: wield.side,
        }),
        _ => None,
    });
    let weapon = || {
        (held.iter())
            .find(|wield| matches!(wield.held, Held::Weapon { .. }))
            .map(|wield| wield.side)
    };
    let free = || match held.iter().find(|wield| wield.held == Held::Shield) {
        Some(shield) if shield.side == Side::Right => Side::Left,
        _ => Side::Right,
    };
    Some(ranged.unwrap_or_else(|| Aimed {
        shot: Shot::Overhand,
        side: weapon().unwrap_or_else(free),
    }))
}

#[cfg(test)]
mod tests;
