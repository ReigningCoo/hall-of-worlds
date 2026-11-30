//! Which side of a creature a blow comes from, by the way it faces: a face is
//! struck only from in front, a back or hind leg only from behind, and a limb
//! on the far side not from the other flank.

use super::part::{Facing, HitPart};
use crate::body::Side;
use crate::facing::{Heading, TURN};
use crate::spot::Spot;

/// Where an attacker stands, as the one it strikes faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sector {
    Front,
    /// On the target's left, or its right.
    Flank(Side),
    Rear,
}

/// Within this of straight ahead (60°) is in front; as far from straight
/// behind, behind; between, a flank.
const FRONT_HALF: u32 = TURN / 6;

impl Sector {
    /// Where `attacker` stands from a target at `target` facing `heading`. In
    /// front when they stand in the same place.
    pub fn of(heading: Heading, target: Spot, attacker: Spot) -> Sector {
        let Some(way) = Heading::towards(target, attacker) else {
            return Sector::Front;
        };
        let apart = u32::from(heading.apart(way));
        if apart <= FRONT_HALF {
            return Sector::Front;
        }
        if apart >= TURN / 2 - FRONT_HALF {
            return Sector::Rear;
        }
        // Headings grow clockwise on the map (east towards south): a little
        // clockwise of straight ahead is on the right hand.
        let clockwise = u32::from(way.0.wrapping_sub(heading.0)) < TURN / 2;
        Sector::Flank(if clockwise { Side::Right } else { Side::Left })
    }

    /// Whether a blow from here can land on `part`.
    pub fn sees(self, part: &HitPart) -> bool {
        let facing_ok = !matches!(
            (part.facing, self),
            (Facing::Front, Sector::Rear) | (Facing::Rear, Sector::Front)
        );
        let far_side =
            matches!((part.side, self), (Some(side), Sector::Flank(from)) if side != from);
        facing_ok && !far_side
    }
}
