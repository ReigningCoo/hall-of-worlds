//! The places a blow can land, what each is worth, and the armour over it.

use super::along::Along;
use crate::body::Side;
use crate::creature::Location;

/// A kind of place on a body a blow can land. Limbs on both sides are told apart
/// by `HitPart::side`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum PartKind {
    /// The skull; on a beast the head but its face.
    Head,
    /// A person's face, or a beast's muzzle or bill.
    Face,
    Neck,
    Shoulder,
    UpperArm,
    Forearm,
    Hand,
    /// A person's chest, or a beast's breast.
    Chest,
    Belly,
    Back,
    /// A person's hips and belt line.
    Waist,
    /// A beast's side.
    Flank,
    /// A beast's hindquarters.
    Rump,
    Thigh,
    Knee,
    Shin,
    Foot,
    /// A foreleg's upper bone (the forearm), then the rest above the foot, then
    /// the foot (hoof, paw).
    ForeUpper,
    ForeLower,
    ForeFoot,
    /// The same on a hind leg: the thigh, the gaskin and cannon, the foot.
    HindUpper,
    HindLower,
    HindFoot,
    /// One of a spider's or a scorpion's legs, whole.
    Leg,
    Tail,
    /// A bird's folded wing, at its side, or a dragon's, along its back.
    Wing,
    /// The whole of a body of jelly, an ooze's or a slime's: its one place
    /// (Bestiary plan PR 14); a floating eye's ball (PR 16).
    Mass,
    /// A floating eye's one great eye, on the front of its ball (Bestiary
    /// plan PR 16).
    Eye,
}

/// Which way a part looks out: one seen only from the front (a face, a chest),
/// only from behind (a back, a tail), or from anywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Facing {
    Front,
    Rear,
    All,
}

impl PartKind {
    /// Harm landing here is times this, per mille: the head and neck most, the
    /// limbs' ends least. First guesses.
    pub fn damage(self) -> u32 {
        use PartKind as P;
        match self {
            P::Head | P::Neck | P::Eye => 1500,
            P::Face => 1400,
            P::Chest | P::Belly | P::Flank => 1100,
            P::Back | P::Mass => 1000,
            P::Waist | P::Rump => 900,
            P::Shoulder | P::Thigh => 800,
            P::UpperArm | P::Knee | P::ForeUpper | P::HindUpper => 700,
            P::Forearm | P::Shin | P::ForeLower | P::HindLower | P::Leg => 600,
            P::Hand | P::Foot | P::ForeFoot | P::HindFoot | P::Wing => 500,
            P::Tail => 400,
        }
    }

    /// Where armour for it is worn (`creature::Location`), which
    /// `protection::guards_on` reads.
    pub fn location(self) -> Location {
        use PartKind as P;
        match self {
            P::Head | P::Face => Location::Head,
            P::Neck => Location::Neck,
            P::Shoulder => Location::Shoulders,
            P::UpperArm | P::Forearm => Location::Arms,
            P::Hand => Location::Hands,
            P::Chest | P::Belly | P::Back | P::Flank | P::Rump | P::Mass | P::Eye => {
                Location::Torso
            }
            P::Waist => Location::Waist,
            P::Thigh | P::Knee | P::Shin | P::Leg => Location::Legs,
            P::Foot => Location::Feet,
            P::ForeUpper | P::ForeLower | P::ForeFoot => Location::Forelegs,
            P::HindUpper | P::HindLower | P::HindFoot => Location::Hindlegs,
            P::Tail => Location::Tail,
            P::Wing => Location::Wings,
        }
    }

    /// Which stretch of its location's limb it is, for a person's arms and legs
    /// (the same share at any size); `None` for the whole of a place.
    pub fn along(self) -> Option<Along> {
        use PartKind as P;
        match self {
            P::UpperArm => Some(Along::upper_arm()),
            P::Forearm => Some(Along::forearm()),
            P::Thigh => Some(Along::thigh()),
            P::Knee => Some(Along::knee()),
            P::Shin => Some(Along::shin()),
            _ => None,
        }
    }

    /// Whether it sticks out towards a foe, so it can be struck at the very edge
    /// of reach: hands and forearms, the lower legs and feet, a tail.
    pub fn leads(self) -> bool {
        use PartKind as P;
        matches!(
            self,
            P::Hand
                | P::Forearm
                | P::Knee
                | P::Shin
                | P::Foot
                | P::ForeLower
                | P::ForeFoot
                | P::HindLower
                | P::HindFoot
                | P::Leg
                | P::Tail
        )
    }
}

/// One place on a particular body a blow can land: its kind, the side for a
/// limb, which way it looks out, how high it is (millimetres above the body's
/// own ground) and how big it is to hit (a weight; `chances` makes shares).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HitPart {
    pub kind: PartKind,
    pub side: Option<Side>,
    pub facing: Facing,
    pub low: i32,
    pub high: i32,
    pub size: u32,
}

impl HitPart {
    pub fn location(&self) -> Location {
        self.kind.location()
    }

    pub fn damage(&self) -> u32 {
        self.kind.damage()
    }

    pub fn along(&self) -> Option<Along> {
        self.kind.along()
    }
}
