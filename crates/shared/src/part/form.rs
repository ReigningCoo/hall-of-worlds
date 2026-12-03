//! `PartForm`: one part as made: what it is, its metal, name, cells and
//! weight (a counted part's, one piece's).

use serde::{Deserialize, Serialize};

use super::grams::{self, of_metal};
use super::{BuckleShape, Fitted, Fitting, PartDesign};
use crate::cask::CaskSize;
use crate::item::Shape;
use crate::material::Material;
use crate::ranged::Head;

/// What one part is like, rolled once.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartForm {
    Buckle {
        shape: BuckleShape,
        metal: Material,
    },
    /// Counted: one piece's form.
    Rivets {
        metal: Material,
    },
    /// A weapon's head, the weapon kept whole.
    Head(Box<Fitted>),
    /// Counted.
    Arrowheads {
        head: Head,
        metal: Material,
    },
    /// Counted.
    BoltHeads {
        head: Head,
        metal: Material,
    },
    /// A set of hoops for one size of cask.
    CaskHoops {
        size: CaskSize,
        metal: Material,
    },
    /// A steel (or other metal) crossbow prod, the crossbow kept whole.
    Prod(Box<Fitted>),
    Fittings {
        fitting: Fitting,
        metal: Material,
    },
}

impl PartForm {
    /// Its metal.
    pub fn metal(&self) -> Material {
        match self {
            Self::Buckle { metal, .. }
            | Self::Rivets { metal }
            | Self::Arrowheads { metal, .. }
            | Self::BoltHeads { metal, .. }
            | Self::CaskHoops { metal, .. }
            | Self::Fittings { metal, .. } => *metal,
            Self::Head(fitted) | Self::Prod(fitted) => fitted.metal().unwrap_or(Material::Iron),
        }
    }

    /// The weapon it becomes, for a head or prod.
    pub fn fitted(&self) -> Option<&Fitted> {
        match self {
            Self::Head(fitted) | Self::Prod(fitted) => Some(fitted),
            _ => None,
        }
    }

    /// The design it was made to (`Field::Part`), if its kind has designs.
    pub fn design(&self) -> Option<PartDesign> {
        Some(match self {
            Self::Buckle { shape, .. } => PartDesign::Buckle(*shape),
            Self::Arrowheads { head, .. } | Self::BoltHeads { head, .. } => PartDesign::Head(*head),
            Self::Head(fitted) => PartDesign::Weapon(super::HeadOf::of(fitted.becomes)?),
            Self::Fittings { fitting, .. } => PartDesign::Fitting(*fitting),
            Self::Rivets { .. } | Self::CaskHoops { .. } | Self::Prod(_) => return None,
        })
    }

    /// "Iron D-ring Buckle", "Steel Bearded Axe Head", "Bronze Barrel Hoops".
    pub fn name(&self) -> String {
        let metal = self.metal().name();
        match self {
            Self::Buckle { shape, .. } => format!("{metal} {} Buckle", shape.name()),
            Self::Rivets { .. } => format!("{metal} Rivets"),
            Self::Head(fitted) => format!("{metal} {} Head", fitted.weapon_name()),
            Self::Arrowheads { head, .. } => format!("{metal} {} Arrowheads", head.name()),
            Self::BoltHeads { head, .. } => format!("{metal} {} Bolt Heads", head.name()),
            Self::CaskHoops { size, .. } => format!("{metal} {} Hoops", size.name()),
            Self::Prod(fitted) => format!("{metal} {} Prod", fitted.weapon_name()),
            Self::Fittings { fitting, .. } => format!("{metal} {}", fitting.name()),
        }
    }

    /// What it (one piece of a counted part) weighs, in grams.
    pub fn grams(&self) -> u32 {
        let metal = self.metal();
        match self {
            Self::Buckle { shape, .. } => of_metal(grams::buckle(*shape), metal),
            Self::Rivets { .. } => of_metal(grams::RIVET_GRAMS, metal),
            Self::Arrowheads { head, .. } => of_metal(grams::head(*head, false), metal),
            Self::BoltHeads { head, .. } => of_metal(grams::head(*head, true), metal),
            Self::CaskHoops { size, .. } => of_metal(grams::hoops(*size), metal),
            Self::Fittings { fitting, .. } => of_metal(grams::fitting(*fitting), metal),
            Self::Head(fitted) | Self::Prod(fitted) => fitted.grams(),
        }
    }

    /// The cells it takes.
    pub fn shape(&self) -> Shape {
        match self {
            Self::CaskHoops { size, .. } => grams::hoops_shape(*size),
            Self::Fittings {
                fitting:
                    Fitting::Hinges | Fitting::Langets | Fitting::CornerPlates | Fitting::ShieldRim,
                ..
            } => Shape::rectangle(1, 2),
            Self::Head(fitted) => grams::fitted_shape(fitted.grams(), false),
            Self::Prod(fitted) => grams::fitted_shape(fitted.grams(), true),
            _ => Shape::rectangle(1, 1),
        }
    }
}
