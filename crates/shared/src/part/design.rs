//! What a part's draft can ask for (`Field::Part`): a buckle's shape, an
//! arrowhead's or bolt head's head, the weapon a head becomes, which
//! fittings. First guesses, from the research's buckles and fittings.

use serde::{Deserialize, Serialize};

use crate::item::ItemKind;
use crate::ranged::Head;

/// A buckle's shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BuckleShape {
    /// A single loop of metal with a pin.
    Frame,
    /// Straight on one side, round on the other.
    DRing,
    /// Two loops, the pin across the middle.
    Double,
    /// With a roller on the frame, easing the strap.
    Roller,
    /// On a plate riveted to the strap's end.
    Plate,
}

impl BuckleShape {
    pub const ALL: [Self; 5] = [
        Self::Frame,
        Self::DRing,
        Self::Double,
        Self::Roller,
        Self::Plate,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Frame => "Frame",
            Self::DRing => "D-ring",
            Self::Double => "Double",
            Self::Roller => "Roller",
            Self::Plate => "Plate",
        }
    }
}

/// A set of fittings: one item a set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Fitting {
    /// A ring round a haft's or handle's end.
    Ferrule,
    /// A pointed cap for a spear's or polearm's foot.
    ButtSpike,
    /// Strips down a haft from its head, against cuts.
    Langets,
    /// A crossbow's nut and trigger.
    CrossbowLock,
    /// A pair of hinges for a lid or door.
    Hinges,
    /// Corner plates for a chest or box.
    CornerPlates,
    /// A domed boss over a shield's grip.
    ShieldBoss,
    /// A shield's metal rim, a strip bent to its outline at Joinery.
    ShieldRim,
}

impl Fitting {
    pub const ALL: [Self; 8] = [
        Self::Ferrule,
        Self::ButtSpike,
        Self::Langets,
        Self::CrossbowLock,
        Self::Hinges,
        Self::CornerPlates,
        Self::ShieldBoss,
        Self::ShieldRim,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Ferrule => "Ferrule",
            Self::ButtSpike => "Butt Spike",
            Self::Langets => "Langets",
            Self::CrossbowLock => "Crossbow Lock",
            Self::Hinges => "Hinges",
            Self::CornerPlates => "Corner Plates",
            Self::ShieldBoss => "Shield Boss",
            Self::ShieldRim => "Shield Rim",
        }
    }
}

/// The weapon a head becomes once hafted (smithing plan decision 14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum HeadOf {
    Axe,
    Spear,
    Polearm,
    Mace,
    Hammer,
}

impl HeadOf {
    pub const ALL: [Self; 5] = [
        Self::Axe,
        Self::Spear,
        Self::Polearm,
        Self::Mace,
        Self::Hammer,
    ];

    /// The weapon's kind.
    pub fn kind(self) -> ItemKind {
        match self {
            Self::Axe => ItemKind::Axe,
            Self::Spear => ItemKind::Spear,
            Self::Polearm => ItemKind::Polearm,
            Self::Mace => ItemKind::Mace,
            Self::Hammer => ItemKind::Hammer,
        }
    }

    /// The one making `kind`, if any.
    pub fn of(kind: ItemKind) -> Option<Self> {
        Self::ALL.into_iter().find(|head| head.kind() == kind)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Axe => "Axe",
            Self::Spear => "Spear",
            Self::Polearm => "Polearm",
            Self::Mace => "Mace",
            Self::Hammer => "Hammer",
        }
    }
}

/// One design a part's draft asks for (`RollRequest::part`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PartDesign {
    Buckle(BuckleShape),
    /// An arrowhead's or bolt head's.
    Head(Head),
    /// The weapon a weapon head becomes.
    Weapon(HeadOf),
    Fitting(Fitting),
}

impl PartDesign {
    pub fn name(self) -> &'static str {
        match self {
            Self::Buckle(shape) => shape.name(),
            Self::Head(head) => head.name(),
            Self::Weapon(head) => head.name(),
            Self::Fitting(fitting) => fitting.name(),
        }
    }
}

/// Arrowheads smiths make: metal ones (fire, whistling and flu-flu heads are
/// Woodwork's on a metal or wooden head).
const ARROW_HEADS: [Head; 5] = [
    Head::Bodkin,
    Head::Broadhead,
    Head::Barbed,
    Head::Trilobate,
    Head::Blunt,
];

/// Bolt heads smiths make.
const BOLT_HEADS: [Head; 3] = [Head::Bodkin, Head::Broadhead, Head::Blunt];

/// The designs `kind` comes in; none for parts without (rivets, hoops,
/// prods) and anything not a part.
pub fn designs(kind: ItemKind) -> Vec<PartDesign> {
    match kind {
        ItemKind::Buckle => BuckleShape::ALL.map(PartDesign::Buckle).to_vec(),
        ItemKind::Arrowheads => ARROW_HEADS.map(PartDesign::Head).to_vec(),
        ItemKind::BoltHeads => BOLT_HEADS.map(PartDesign::Head).to_vec(),
        ItemKind::WeaponHead => HeadOf::ALL.map(PartDesign::Weapon).to_vec(),
        ItemKind::Fittings => Fitting::ALL.map(PartDesign::Fitting).to_vec(),
        _ => Vec::new(),
    }
}
