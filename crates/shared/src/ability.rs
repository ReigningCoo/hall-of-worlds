//! Abilities: named things a creature can do, which will hook onto skills. See
//! `docs/context/shared/ability.md`.
//!
//! Active ones are done when asked (and can go on the action bar), toggles
//! turned on and off there; passive ones work by themselves. Every creature
//! knows Attack, Defend, Magic, Sneak and Search; others come with its kind, from a skill
//! (`skill.rs`) or are learned (`Learned`), and some need a tool (`tool.rs`).

use serde::{Deserialize, Serialize};

mod bar;
mod bar_slot;
mod description;
mod knowing;
mod leans;
mod learned;
mod skill;
mod tool;

pub use bar::{ActionBar, BAR_SLOTS, BarChange, BarRefusal};
pub use bar_slot::{BarSlot, BarThing, usable_from_bar};
pub use knowing::{known, known_by_kind};
pub use learned::Learned;
pub use skill::{ALCHEMY, TRAPS};

/// Something a creature can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Ability {
    Flutter,
    Kick,
    NightVision,
    Trample,
    // New abilities go at the end: messages carry one by its place in this list.
    /// Striking with what is held, or without: every creature knows it.
    Attack,
    /// Moving slowly and quietly, under the pace Sneaking is learned at
    /// (`energy::SNEAK_TICKS_PER_CELL`): a toggle every creature knows.
    Sneak,
    /// Vegetables, nuts or seeds pressed into a bottle of oil: from Alchemy,
    /// with an oil press (`tool`).
    PressOil,
    /// A process of apparatus steps worked through the Alchemy panel
    /// (`shared::alchemy`): from Alchemy, with an apparatus carried. Saved
    /// bars' Grind and Brew (retired with the Alchemy plan) load as it.
    #[serde(alias = "Grind", alias = "Brew")]
    Alchemy,
    /// Empty bottles filled at water faced, one after another (`potion`'s
    /// `collect`): learned on a first empty bottle.
    CollectWater,
    /// A tree faced felled for logs, with a one-handed axe held
    /// (`shared::woodcutting`): learned on first wielding one.
    FellTree,
    /// A log split into kindling, with a one-handed axe held: learned with
    /// Fell Tree.
    CutKindling,
    /// Fruit pressed into juice, into a carried cask or vessel
    /// (`shared::juice`): from Alchemy, with an oil press.
    PressJuice,
    /// A cask of juice, cordial, or water with fruit or grain set fermenting
    /// with yeast (`shared::ferment`): from Fermenting.
    Ferment,
    /// A campfire lit on the ground faced, or the one faced fed, with a piece
    /// of kindling (`shared::campfire`): learned on first carrying kindling.
    MakeCampfire,
    /// A process of tool steps in rows worked through the Cooking panel
    /// (`shared::cooking`): from Cooking, at a hearth, a town, a campfire or
    /// with what is carried.
    Cook,
    /// Opens the spell design panel, where spells are made for the spellbook
    /// (`shared::spell`, magic plan): every creature knows it.
    Magic,
    /// Shooting or throwing with the ranged weapon or throwing blade held
    /// (`shared::ranged`, ranged weapons plan PR 4): learned on first holding
    /// one.
    RangedAttack,
    /// Raising the guard for a moment with the shield held, or else the
    /// weapon (`combat::defend`, shields plan PR 5): every creature knows it.
    Defend,
    /// A blow with the shield held, on the Unarmed skill (`combat`'s
    /// `bash.rs`, shields plan PR 7): learned on first holding a shield.
    Bash,
    /// A row of woodworking tool steps worked through the Woodwork panel
    /// (`shared::woodwork`): from Woodwork, at a Workbench, a town or with
    /// what is carried.
    Woodwork,
    /// Putting furniture carried (or lying in reach) down in the player's own
    /// room at The Way Inn, or taking back what they put there (woodwork
    /// plan PR 6): learned on first carrying a piece of furniture.
    Place,
    /// A row of smithing steps worked through the Smithing panel
    /// (`shared::smithing`, smithing plan PR 3): from Smithing, at a Forge, a
    /// town or with what is carried.
    Smith,
    /// The weapon in the next sheath, scabbard or frog hung at the belt drawn
    /// into a hand, the held one put back first if its holder is empty
    /// (`shared::sheath`'s `draw.rs`, leatherwork plan PR 2): learned on first
    /// hanging one.
    DrawWeapon,
    /// Tanning hides at a Tannery and a row of leatherworking tool steps,
    /// through the Leatherwork panel (`shared::tanning`,
    /// `shared::leatherwork`, leatherwork plan PR 5): from Leatherwork, at a
    /// Tannery or a Leatherworker's Bench, a town or with what is carried.
    Leatherwork,
    /// A row of tailoring tool steps through the Tailoring panel
    /// (`shared::tailoring`, tailoring plan PR 5): fibre carded, spun, woven,
    /// dyed, or a design cut out and sewn; from Tailoring, at a Spinning
    /// Wheel, Loom or Tailor's Table, a town or with what is carried.
    Tailor,
    /// Two rows of jewellery tool steps (`shared::jewellery`, jewellery plan PR 3): blanks cast and
    /// worked, a ring or necklace finished, a gem cut or reset; from Jewellery, at a bench or anywhere.
    Jewellery,
    /// A melt or a blowing at a Glass Furnace (`shared::glassblowing`, glass and pottery plan PR
    /// 4): Glass stock melted, or a bottle, vessel or apparatus blown; from Glassblowing.
    Glassblowing,
    /// A forming at a Potter's Wheel or a firing at a Kiln (`shared::pottery`, glass and pottery
    /// plan PR 4): Greenware thrown, or a pot fired, perhaps glazed; from Pottery.
    Pottery,
    /// A worn item mended with the right tools, or a crafting tool cleaned
    /// (`durability::plan_repair`, durability plan PR 5): learned when
    /// something carried can first be repaired or cleaned.
    Repair,
    /// Looking about carefully while it is on (`shared::search`, hidden pois
    /// plan PR 3): moves at Sneak's pace without its quiet, a world map step
    /// takes twice as long, and hidden pois further off and secret doors
    /// within touching distance are found. Every creature knows it.
    Search,
    /// Looking for traps alone while on (`trap`'s `Look`, traps plan PR 6): twice Search's
    /// chance, naming the kind and finding the safety; at Search's pace. From Traps.
    DetectTraps,
    /// A known trap beside the player made safe (`trap::disarm`), its parts left on the ground;
    /// failing badly sets it off. From Traps.
    DisarmTrap,
    /// A trap or trigger carried set beside the player, perhaps after one of theirs (`trap`'s
    /// `own.rs`): catching only mobs and animals, at most 10, gone after 2 real days. From Traps.
    SetTrap,
}

/// Whether an ability is done when asked, or works by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// Done when asked: it can go on the action bar.
    Active,
    /// Always at work: it can't go on the action bar.
    Passive,
    /// Turned on and off when asked, on the action bar: on until turned off.
    Toggle,
}

impl Ability {
    /// Every ability, in the order they are listed to players.
    pub const ALL: [Ability; 33] = [
        Self::Attack,
        Self::RangedAttack,
        Self::Defend,
        Self::Bash,
        Self::DrawWeapon,
        Self::Magic,
        Self::Sneak,
        Self::Search,
        Self::DetectTraps,
        Self::DisarmTrap,
        Self::SetTrap,
        Self::Flutter,
        Self::Kick,
        Self::NightVision,
        Self::Trample,
        Self::PressOil,
        Self::PressJuice,
        Self::Alchemy,
        Self::Cook,
        Self::Woodwork,
        Self::Smith,
        Self::Leatherwork,
        Self::Tailor,
        Self::Jewellery,
        Self::Glassblowing,
        Self::Pottery,
        Self::Repair,
        Self::Place,
        Self::Ferment,
        Self::CollectWater,
        Self::FellTree,
        Self::CutKindling,
        Self::MakeCampfire,
    ];

    /// What it is called.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Attack => "Attack",
            Self::Flutter => "Flutter",
            Self::Kick => "Kick",
            Self::NightVision => "Night Vision",
            Self::Trample => "Trample",
            Self::Sneak => "Sneak",
            Self::PressOil => "Press Oil",
            Self::PressJuice => "Press Juice",
            Self::Alchemy => "Alchemy",
            Self::CollectWater => "Collect Water",
            Self::FellTree => "Fell Tree",
            Self::CutKindling => "Cut Kindling",
            Self::Ferment => "Ferment",
            Self::MakeCampfire => "Make Campfire",
            Self::Cook => "Cook",
            Self::Magic => "Magic",
            Self::RangedAttack => "Ranged Attack",
            Self::Defend => "Defend",
            Self::Bash => "Bash",
            Self::Woodwork => "Woodwork",
            Self::Place => "Place",
            Self::Smith => "Smith",
            Self::DrawWeapon => "Draw Weapon",
            Self::Leatherwork => "Leatherwork",
            Self::Tailor => "Tailor",
            Self::Jewellery => "Jewellery",
            Self::Glassblowing => "Glassblowing",
            Self::Pottery => "Pottery",
            Self::Repair => "Repair",
            Self::Search => "Search",
            Self::DetectTraps => "Detect Traps",
            Self::DisarmTrap => "Disarm Trap",
            Self::SetTrap => "Set Trap",
        }
    }

    /// Whether it harms someone (or a door): Attack, Ranged Attack, Kick,
    /// Trample and Bash. None
    /// of these can be used in The Way Inn (`shared::inn`), where nothing
    /// may harm anyone.
    pub const fn harms(self) -> bool {
        matches!(
            self,
            Self::Attack | Self::RangedAttack | Self::Kick | Self::Trample | Self::Bash
        )
    }

    /// Whether it is done when asked or works by itself.
    pub const fn use_kind(self) -> Use {
        match self {
            Self::NightVision => Use::Passive,
            Self::Sneak | Self::Search | Self::DetectTraps => Use::Toggle,
            Self::Attack
            | Self::Flutter
            | Self::Kick
            | Self::Trample
            | Self::PressOil
            | Self::PressJuice
            | Self::Alchemy
            | Self::CollectWater
            | Self::FellTree
            | Self::CutKindling
            | Self::Ferment
            | Self::MakeCampfire
            | Self::Cook
            | Self::Woodwork
            | Self::Smith
            | Self::Leatherwork
            | Self::Tailor
            | Self::Jewellery
            | Self::Glassblowing
            | Self::Pottery
            | Self::Repair
            | Self::Place
            | Self::Magic
            | Self::RangedAttack
            | Self::Defend
            | Self::Bash
            | Self::DrawWeapon
            | Self::DisarmTrap
            | Self::SetTrap => Use::Active,
        }
    }

    /// Whether it is done (or turned on and off) when asked, and so can go on
    /// the action bar.
    pub const fn is_active(self) -> bool {
        matches!(self.use_kind(), Use::Active | Use::Toggle)
    }

    /// Whether it is turned on and off rather than done.
    pub const fn is_toggle(self) -> bool {
        matches!(self.use_kind(), Use::Toggle)
    }

    /// Whether it may be made automatic on the action bar, to be done whenever it
    /// can be (owner, 2026-11-07): only what is safe to leave on, as it waits
    /// until it can be done. Attack (a target, in reach, an enemy) and
    /// Ranged Attack (an enemy targeted, in range: ranged weapons plan PR 6)
    /// and Defend (an enemy targeted and near, once recharged: shields plan
    /// PR 5) and Bash (as Attack: PR 7) so far; spells by their own rule (`spell::auto_cast`).
    pub const fn can_be_automatic(self) -> bool {
        matches!(
            self,
            Self::Attack | Self::RangedAttack | Self::Defend | Self::Bash
        )
    }
}

#[cfg(test)]
mod tests;
