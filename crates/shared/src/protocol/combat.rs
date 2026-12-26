//! What becomes of an ability used: for `ServerMessage::AbilityLanded`.

use serde::{Deserialize, Serialize};

use crate::item::Quality;
use crate::vitals::Points;

/// How an ability's wind-up ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Landed {
    /// It did this much harm, and the one hit has this much of their Health
    /// left, per mille (for health bars over tokens); a blow says where it
    /// landed and how it harmed (`None` for spells, which hit the whole body),
    /// whether it was a critical, and what kind of harm it was.
    Hit {
        harm: Points,
        left: u16,
        struck: Option<crate::combat::Struck>,
        critical: bool,
        kind: crate::combat::HarmKind,
    },
    /// A shot or throw left (Ranged Attack): what became of it follows as
    /// `ShotNews`, and a `Hit` on whoever it harmed.
    Loosed,
    /// Its target was no longer there to be reached (`shared::combat::in_reach`).
    Fizzled,
    /// It was called off before it landed.
    Cancelled,
    /// A spell's first step landed and its Mana was paid (`target` the
    /// first it hit, if any); what each step does follows as its own
    /// `AbilityLanded`s, `Healed` and the like (magic plan PR 5).
    Cast,
    /// It gave this much Health (some of it lost if beyond the most), and the
    /// one healed has this much left, per mille.
    Healed { amount: Points, left: u16 },
    /// A kick landed on a door (`target` is `None`): this much of it is left,
    /// per mille; 0 means it broke.
    Door { left: u16 },
    /// A bottle was filled with this water (Collect Water: `target` is
    /// `None`).
    Filled(crate::potion::Water),
    /// A bottle was filled with this oil (Press Oil: `target` is `None`).
    Pressed(crate::potion::Oil),
    /// One run of an Alchemy process ended (`target` is `None`): what came
    /// of it, the Salt an Alembic left (on success), and how many runs of
    /// the order are left.
    Alchemy {
        made: Alchemised,
        salt: u32,
        left: u32,
    },
    /// Fruit was pressed (Press Juice: `target` is `None`): this many
    /// millilitres of juice went into a cask or vessel.
    Juiced(u32),
    /// A blow of Fell Tree landed (`target` is `None`): the tree is `done`
    /// per mille felled, 1000 when it fell.
    Chopped { done: u16 },
    /// A log was split (Cut Kindling: `target` is `None`) into this many
    /// pieces of kindling.
    Split(u32),
    /// A cask was set fermenting (Ferment: `target` is `None`): ready in this
    /// many game days.
    Fermented { days: u32 },
    /// A campfire was lit or fed (Make Campfire: `target` is `None`): it has
    /// this many pieces of kindling left.
    Campfire { pieces: u8 },
    /// A fire was put out (`ClientMessage::Extinguish`: `target` is `None`),
    /// this many pieces of kindling left unburnt.
    Extinguished { kindling: u8 },
    /// One run of a cooking process ended (Cook: `target` is `None`): what
    /// came of it, the Ash a hearth left, and how many runs are left.
    Cooked { made: Cooked, ash: u32, left: u32 },
    /// A moromi was pressed (Press Oil: `target` is `None`) into this many
    /// bottles of soy sauce (cooking plan PR 12).
    SoySauce { bottles: u32 },
    /// A shot or throw was stopped by the shield of the one it met (shields
    /// plan PR 4): no harm. Told to the shooter (`target` the one it met)
    /// and to a player whose shield stopped it (`who` the shooter).
    Blocked,
    /// One run of a woodworking order ended (Woodwork: `target` is `None`):
    /// what came of it and how many runs are left.
    Woodwork { made: Woodworked, left: u32 },
    /// One run of a smithing order ended (Smith: `target` is `None`): what
    /// came of it and how many runs are left.
    Smith { made: Smithed, left: u32 },
    /// One run of a leatherwork order ended (Leatherwork: `target` is
    /// `None`): what came of it and how many runs are left.
    Leatherwork { made: Leathered, left: u32 },
    /// One run of a tailoring order ended (Tailor: `target` is `None`):
    /// what came of it and how many runs are left.
    Tailor { made: Tailored, left: u32 },
    /// One run of a jewellery order ended (Jewellery: `target` is `None`):
    /// what came of it and how many runs are left.
    Jewellery { made: Jewelled, left: u32 },
    /// One run of a glassblowing order ended (Glassblowing: `target` is
    /// `None`): what came of it and how many runs are left.
    Glass { made: Crafted, left: u32 },
    /// One run of a pottery order ended (Pottery: `target` is `None`): what
    /// came of it and how many runs are left.
    Pottery { made: Crafted, left: u32 },
    /// A repair or cleaning landed (Repair, durability plan PR 5: `target`
    /// is the item): its condition now, in hundredths of a percent.
    Repaired { now: u16 },
    /// Disarming a trap ended (Disarm Trap, traps plan PR 6: `target` is
    /// `None`): disarmed, nothing, or set off.
    Disarmed(crate::trap::Disarmed),
    /// Setting a trap ended (Set Trap, traps plan PR 6: `target` is
    /// `None`): what was set, or why not.
    TrapSet(Result<crate::trap::TrapLaid, crate::trap::SetRefused>),
    /// Offering food to tame an animal ended (Tame, companions plan PR 8:
    /// `target` the animal): what came of it.
    Tamed(crate::companion::tame::Taming),
}

/// What one run of an Alchemy process made (`Landed::Alchemy`). The
/// ingredients are used up whatever it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Alchemised {
    /// The chance roll failed.
    Failed,
    /// It worked, but came to nothing worth keeping.
    Nothing,
    /// It made this many of something at this quality: a Paste or Ointment,
    /// or bottles of potion (`ItemKind::Bottle`).
    Made {
        kind: crate::item::ItemKind,
        count: u32,
        quality: Quality,
    },
    /// It made this many bottles of pure alcohol (which has no quality).
    Alcohol { count: u32 },
    /// It filtered Dirty Water into this many bottles of Water.
    Water { count: u32 },
}

/// What one run of a cooking process made (`Landed::Cooked`). The
/// ingredients are used up whatever it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cooked {
    /// The chance roll failed.
    Failed,
    /// It worked: its first output, this many of a kind (a Dish's servings,
    /// an intermediate) at this quality, and how many outputs it gave in all.
    Made {
        kind: crate::item::ItemKind,
        count: u32,
        quality: Quality,
        outputs: u32,
    },
}

/// What one run of a woodworking order made (`Landed::Woodwork`). What it
/// used is used up whatever it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Woodworked {
    /// The chance roll failed.
    Failed,
    /// A log or piece was processed into this many pieces of this blank,
    /// and this many pieces of kindling from the offcuts.
    Processed {
        blank: crate::woodwork::Blank,
        pieces: u32,
        kindling: u32,
    },
    /// It made this many of a kind at this quality, and this many pieces of
    /// kindling from the offcuts.
    Made {
        kind: crate::item::ItemKind,
        count: u32,
        quality: Quality,
        kindling: u32,
    },
}

/// What one run of a smithing order made (`Landed::Smith`). An ingot,
/// ingots or kindling it used are used up whatever it was; a blank being
/// finished is kept on a failure, a step poorer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Smithed {
    /// The chance roll failed.
    Failed,
    /// The quench failed: the blank is back a step poorer, to be finished
    /// again.
    QuenchFailed,
    /// It made one of a kind (a work piece, an ingot or the finished item)
    /// at this quality.
    Made {
        kind: crate::item::ItemKind,
        quality: Quality,
    },
}

/// What one run of a leatherwork order made (`Landed::Leatherwork`). What
/// it used is used up whatever came of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Leathered {
    /// The chance roll failed.
    Failed,
    /// A hide went into the Vat, to come out as this tannage in so many game
    /// minutes; `spoilt` if the tanning failed (it gives nothing).
    Soaking {
        tannage: crate::material::Material,
        minutes: u64,
        spoilt: bool,
    },
    /// It made this many of a kind at this quality.
    Made {
        kind: crate::item::ItemKind,
        count: u32,
        quality: Quality,
    },
}

/// What one run of a tailoring order made (`Landed::Tailor`). What it used
/// is used up whatever came of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tailored {
    /// The chance roll failed.
    Failed,
    /// It made this many of a kind at this quality: a piece of fibre,
    /// thread or cloth (`grams` of it), or what a design makes.
    Made {
        kind: crate::item::ItemKind,
        count: u32,
        grams: Option<u32>,
        quality: Quality,
    },
}

/// What one run of a jewellery order made (`Landed::Jewellery`). A failure
/// uses up the metal, blanks, abrasive and rough gem, never the gems to set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Jewelled {
    /// The chance roll failed.
    Failed,
    /// It made this many things, the first of this kind, at this quality: a
    /// blank or two, a ring or necklace, a cut stone, or a piece reset.
    Made {
        kind: crate::item::ItemKind,
        count: u32,
        quality: Quality,
    },
}

/// What one run of a glassblowing or pottery order made (`Landed::Glass`,
/// `Landed::Pottery`). A failure uses up what it took.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Crafted {
    /// The chance roll failed.
    Failed,
    /// It made this many things, the first of this kind, at this quality:
    /// Glass stock, a blown piece, Greenware or a fired pot.
    Made {
        kind: crate::item::ItemKind,
        count: u32,
        quality: Quality,
    },
}
