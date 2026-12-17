//! Which attributes each ability leans on (`Ability::leans`).

use super::Ability;
use crate::sheet::Attribute;

impl Ability {
    /// The attributes it leans on (first guesses, owner OK 2026-11-07), which colour
    /// it: Attack as the combat skills (it may follow the weapon held's skill later),
    /// the kinds' own by what their bodies do.
    pub const fn leans(self) -> &'static [Attribute] {
        use Attribute::*;
        match self {
            Self::Attack | Self::Kick | Self::Bash => &[Strength, Agility],
            // As Defence, which it raises.
            Self::Defend => &[Agility, Perception],
            // Trample by its body; Fell Tree and Cut Kindling as their skill,
            // Woodcutting.
            Self::Trample | Self::FellTree | Self::CutKindling => &[Strength, Toughness],
            // Handwork with heavy tools.
            Self::Woodwork => &[Agility, Strength],
            // Heavy blows placed well, as its sub-skills Power and Precision.
            Self::Smith => &[Strength, Agility],
            // Cutting and stitching by hand.
            Self::Leatherwork => &[Agility, Perception],
            // Fine handwork: drawing thread, cutting and stitching.
            Self::Tailor => &[Agility, Perception],
            // Fine work by hand and eye.
            Self::Jewellery => &[Agility, Perception],
            // Hot glass gathered and turned with care; clay thrown by hand.
            Self::Glassblowing => &[Agility, Toughness],
            Self::Pottery => &[Agility, Perception],
            // Careful handwork with tools.
            Self::Repair => &[Agility, Perception],
            // Carrying and setting down heavy pieces.
            Self::Place => &[Strength],
            Self::Flutter => &[Agility],
            // Fire-making, as survival.
            Self::MakeCampfire => &[Toughness, Perception],
            // As its skill, Water.
            // Collect Water and Ferment as their skills, Water and Fermenting.
            // Cook as its skill, Cooking.
            Self::NightVision | Self::CollectWater | Self::Ferment | Self::Cook => &[Perception],
            // Looking about, as Observation.
            Self::Search | Self::DetectTraps => &[Perception],
            // As their branch, Traps.
            Self::DisarmTrap | Self::SetTrap => &[Agility, Intellect],
            // As Animals, Taming's branch.
            Self::Tame => &[Empathy],
            // Quick hands.
            Self::Sneak | Self::DrawWeapon => &[Agility],
            // As the ranged skills.
            Self::RangedAttack => &[Agility, Perception],
            // As their skill, Alchemy.
            Self::PressOil | Self::PressJuice | Self::Alchemy => &[Intellect],
            // As spells' Form, which every spell uses.
            Self::Magic => &[Intellect, Will],
        }
    }
}
