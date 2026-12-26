//! What players and mobs share in a fight on the server: an ability winding up,
//! and counting attacks. The rules are `shared::combat`'s; who does what is in
//! `connections/combat.rs` (players) and `entities/fight.rs` (mobs).

use shared::combat::{Critical, Swing};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::rng::{Rng, Seed};
use shared::skill::{SkillId, Windows};
use shared::vitals::{Limits, Vital, Vitals};

mod sounds;

/// What an ability winding up will do when it lands.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Act {
    /// An attack.
    Strike(Swing),
    /// A spell's wind-up (players only): the spell is the client's
    /// `casting` (`connections/cast.rs`).
    Cast,
    /// A shot or throw (players only, `connections/shoot.rs`) at
    /// `Pending::target`, or the way they face when that is themselves, with
    /// this in hand: a player holding something else by then shoots nothing.
    Shoot(Id),
    /// A kick at a creature (`Pending::target`).
    Kick(Swing),
    /// A bash with the shield held at a creature (`Pending::target`,
    /// `connections/bash.rs`).
    Bash(Swing),
    /// A kick at the door at this cell of the player's level.
    KickDoor((i64, i64)),
    /// A bottle being filled at the water faced (players only).
    CollectWater,
    /// A bottle being filled with oil pressed (players only): what is
    /// pressed is the client's `pressing`.
    PressOil,
    /// Fruit being pressed into juice (players only): the fruit is the
    /// client's `pressing`.
    PressJuice,
    /// A run of an Alchemy process (players only): the order is the client's
    /// `alchemy`.
    Alchemy,
    /// A blow at the tree at this cell of the player's level, `ticks` long
    /// (players only, `connections/fell_tree.rs`).
    FellTree {
        at: (i64, i64),
        ticks: u64,
    },
    /// A log being split into kindling (players only).
    CutKindling(shared::woodcutting::LogAt),
    /// A campfire being lit or fed at a cell of the player's level (players
    /// only, `connections/campfire.rs`).
    MakeCampfire(crate::sites::FireTarget),
    /// A campfire or fireplace being put out (players only,
    /// `connections/campfire/extinguish.rs`).
    Extinguish(crate::sites::FireTarget),
    /// A dark gate being relit (players only, `connections/combat/relight.rs`).
    Relight(shared::hall::GateAddress),
    /// A cask being set fermenting (players only): the order is the client's
    /// `fermenting`.
    Ferment,
    /// A run of a cooking process (players only): the order is the client's
    /// `cooking`.
    Cook,
    /// A run of a woodworking order (players only): the order is the
    /// client's `woodwork`.
    Woodwork,
    /// A run of a smithing order (players only): the order is the client's
    /// `smithing`.
    Smith,
    /// A run of a leatherwork order (players only): the order is the
    /// client's `leatherwork`.
    Leatherwork,
    /// A run of a tailoring order (players only): the order is the client's
    /// `tailoring`.
    Tailor,
    /// A run of a jewellery order (players only): the order is the client's
    /// `jewellery`.
    Jewellery,
    /// A run of a glassblowing or pottery order (players only): the order
    /// is the client's `glass_pottery`.
    Glassblow,
    Pottery,
    /// An item being repaired or a crafting tool cleaned (players only,
    /// `connections/bench/repair.rs`): the item, carried or on the bench faced.
    Repair(shared::id::Id),
    /// A shield being set on the ground or taken up (players only,
    /// `ground/shield.rs`): no shield guards them meanwhile.
    Shield(crate::ground::ShieldMove),
    /// A known trap beside the player being disarmed (players only,
    /// `sites/traps/disarm.rs`): where it is kept, and its id.
    DisarmTrap(crate::sites::traps::TrapPlace, shared::id::Id),
    /// A trap or trigger carried being set (players only,
    /// `sites/traps/set.rs`).
    SetTrap(crate::sites::traps::SetOrder),
    /// Food being offered to a wild animal to tame it (players only,
    /// `connections/tame.rs`): the most in a group, for the room it needs.
    Tame(u8),
    /// A breath being drawn (mobs only, `entities/breath.rs`): what, from
    /// which mouth, and the way it was aimed as it began. The target is only
    /// who that was.
    Breathe {
        kind: shared::breath::BreathKind,
        mouth: u8,
        aim: shared::breath::Aim,
    },
}

/// An ability begun and not landed yet.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pending {
    /// Who it is aimed at (a player healing themselves: their own id).
    pub target: Id,
    pub act: Act,
    /// The action tick it lands at.
    pub lands_at: u64,
}

/// One creature's part in fighting: what it is winding up, how many attacks
/// it has made (so hands take turns), until when its last blow off its
/// natural zone leaves its Defence lowered, and whose hidden parts it has met
/// in the fights it is in; and, for a player, a bleeding wound and who gave
/// it (`connections/combat/bleed.rs`; a mob keeps its own with its spells).
#[derive(Clone, Debug, Default)]
pub(crate) struct Fight {
    pub pending: Option<Pending>,
    /// The `lands_at` of the last wind-up heard to begin (`begins`).
    pub heard: Option<u64>,
    pub attacks: u64,
    pub out_of_position: shared::combat::OutOfPosition,
    pub revealed: shared::combat::Revealed,
    pub bleed: Option<(shared::combat::Bleed, Id)>,
    /// The tick a player was last killed at (`Client::died_on`).
    pub died: Option<u64>,
    /// A caster mob's own casting lately (`entities::choice`'s cast).
    pub cast: crate::entities::CastMemory,
    /// A mob's potions and its drinking lately (`entities::choice`'s drink).
    pub drink: crate::entities::DrinkMemory,
    /// The action tick a mob may next draw breath at (`entities/breath.rs`).
    pub breath_ready: u64,
    /// Whom a mob's coils hold, and until when (`entities/grip.rs`).
    pub gripping: Option<(Id, u64)>,
}

impl Fight {
    /// A blow by `attacker` landing on this creature at `tick`: its critical,
    /// if it is one (caught `off_guard`, a hidden part met for the first time
    /// this fight: blunt weapons plan PR 9, or a critical by skill the blow
    /// rolled, `skilled`: combat feedback plan PR 2).
    pub(crate) fn critical(
        &mut self,
        attacker: Id,
        (off_guard, hidden, skilled): (bool, bool, bool),
        tick: u64,
    ) -> Option<Critical> {
        let first = self.revealed.struck(attacker, hidden, tick);
        (Critical::of_blow(off_guard))
            .or(Critical::of_hidden(first))
            .or(Critical::of_skill(skilled))
    }
}

/// A player's open practice windows (`shared::skill::Windows`): one per skill, and
/// one per kind of creature for the blocks spent fighting it; and whether they
/// sneak, with their recent steps for Sneaking's pace. Not saved.
#[derive(Clone, Debug, Default)]
pub(crate) struct Learning {
    pub skills: Windows<SkillId>,
    pub foes: Windows<CreatureKind>,
    pub sneak: crate::connections::Sneak,
}

/// A creature harmed this tick, for others who see it (`ServerWorld::harmed`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Harm {
    /// Who was harmed.
    pub id: Id,
    /// How much harm it took.
    pub harm: shared::vitals::Points,
    /// Health left, per mille.
    pub left: u16,
    /// The players told already, by `AbilityLanded`: the one who struck,
    /// the one struck, or both; none when no one was (a poison working).
    pub told: [Option<Id>; 2],
    /// Where a blow struck (`None` for spells and poison).
    pub struck: Option<shared::combat::Struck>,
    /// Whether it was a critical.
    pub critical: bool,
    /// What kind of harm it was.
    pub how: shared::combat::HarmKind,
}

/// How many action ticks this much energy takes to come back, at this speed.
pub(crate) fn ticks_for(energy: u32, speed: u32) -> u64 {
    u64::from(energy).div_ceil(u64::from(speed.max(1)))
}

/// The luck of a blow, the same whoever asks: from the tick and who is in it.
pub(crate) fn luck(tick: u64, attacker: Id, defender: Id) -> Rng {
    let (a, b) = attacker.0.as_u64_pair();
    let (c, d) = defender.0.as_u64_pair();
    let hash = Seed::new(tick)
        .derive("blow")
        .at(&[a as i64, b as i64, c as i64, d as i64]);
    Seed::new(hash).rng()
}

/// How much Health is left, per mille of the most: for health bars.
pub(crate) fn health_left(vitals: &Vitals, limits: Limits, now: u64) -> u16 {
    let most = u64::from(limits.health.max(1)) * 1000;
    let left = u64::from(vitals.at(Vital::Health, limits, now).milli());
    (left * 1000 / most).min(1000) as u16
}
