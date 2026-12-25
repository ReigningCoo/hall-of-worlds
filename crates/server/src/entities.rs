//! Who else is on a map: the mobs on site levels in use, shared by everyone on them, what they
//! do, and telling each player who they see. A level is kept while someone is there, a while
//! after, and while any mob on it isn't settled (a chasing mob is never left at the stairs).

use crate::combat::Fight;
use crate::storage::SiteId;
use shared::energy::{Energy, SITE_SCALE};
use shared::sheet::{Appearance, Attributes};
use shared::{combat::Wielded, creature::CreatureKind, dungeon::Level, id::Id, mob::Memory};
use shared::{movement::STRAIGHT_COST, vitals::Vitals, wear::WornLook};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

mod acted;
mod alert;
mod archer;
mod bleed;
mod brain;
mod breakout;
mod chill;
mod choice;
mod close_in;
mod colony;
pub(crate) mod companion;
mod cornered;
mod crossing;
mod curious;
#[cfg(test)]
mod curious_tests;
mod defend;
#[cfg(test)]
mod defend_tests;
mod desire;
mod dev_gift;
mod dev_mob;
mod doing;
mod doors;
mod doubling_back;
mod entangle;
mod escortee;
mod facing;
#[cfg(test)]
mod facing_tests;
mod feeling;
mod feeling_shown;
mod fight;
mod flight;
mod foes;
mod forget_spawn;
mod gaze;
mod gear;
mod guards;
mod harmed;
mod harmed_by;
mod heal;
pub(crate) mod heard;
#[cfg(test)]
mod heard_tests;
mod hunt;
mod inn_folk;
mod inspect;
#[cfg(test)]
mod light_tests;
mod made;
mod mob_blows;
mod mob_caster;
mod moves;
mod nearest_free;
mod noise;
#[cfg(test)]
mod noise_tests;
mod notice;
mod on_ground;
mod population;
mod populations;
mod queen;
mod quest_mobs;
mod regear;
#[cfg(test)]
mod remake_for_tests;
mod run;
mod scent;
mod shot;
mod shove;
mod spells;
mod split;
mod stagger;
#[cfg(test)]
mod stagger_tests;
mod stairs_taken;
mod steps;
mod suited;
#[cfg(test)]
mod swim_tests;
mod sync;
mod target;
mod tell;
mod territory;
mod think;
mod timid;
mod tracking;
mod watching;
#[cfg(test)]
mod watching_tests;
mod wild;
mod wound;

pub(crate) use acted::Acted;
pub(crate) use alert::tell_alerts;
pub(crate) use archer::{MobShot, take_mob_ammo};
#[cfg(test)]
pub(crate) use bleed::is_bleeding;
pub(crate) use bleed::{bleed_mob, bleed_mobs};
#[cfg(feature = "debug-api")]
pub(crate) use brain::brain_report;
pub(crate) use chill::chill_mob;
pub(crate) use choice::{CastMemory, DrinkMemory, Scores, Ways};
use crossing::{Crossing, Hop, cross};
pub(crate) use dev_gift::{give_to_mob, mob_in_sight};
pub(crate) use dev_mob::dev_mobs;
pub use doing::Doing;
pub(crate) use doors::{MobDoors, Opened};
use doubling_back::Pacing;
#[cfg(test)]
pub(crate) use entangle::is_tangled;
pub(crate) use entangle::{entangle_mob, entangled_mob, free_mob, held_mob, trapped};
pub(crate) use escortee::{Escortee, escortee_mob, escortee_worn};
pub(crate) use fight::{MobBlow, StrikeWith, Striker, hit_mob};
use gear::dressed;
pub(super) use gear::{give, give_within, kill};
pub(crate) use harmed::{Harmer, MobHit, harm_mob};
use harmed_by::HarmedBy;
pub(crate) use harmed_by::Kill;
#[cfg(test)]
pub(crate) use harmed_by::killed_by;
pub(crate) use heal::{SpellMob, Viewer, heal_mob, mobs_for_spell};
pub(crate) use inn_folk::{inn_mob, inn_mob_wearing};
#[cfg(test)]
pub(crate) use made::BOSS_NUMBER;
pub(crate) use made::INN_NUMBERS;
pub(crate) use mob_blows::mob_out_of_position;
pub(crate) use mob_caster::{
    mob_caster, mob_unfriendly_to, restore_mob_mana, spend_mob_mana, turn_mob_to,
};
use moves::{Taken, act, take_step};
use nearest_free::nearest_free;
pub(crate) use noise::make_noise;
use notice::{Maps, Someone, Spot, cells_apart, everyone_playing};
pub(crate) use populations::{Populations, arena_view};
pub(crate) use quest_mobs::boss_spawn;
pub(super) use run::run_mobs;
pub(crate) use scent::Scents;
pub(crate) use shot::{Shooter, ShotOnMob, lodge, pierce_mob, shoot_mob};
pub(crate) use shove::{knock_mob, shove, shoved_to};
use spells::MobSpells;
pub(crate) use spells::{dispel_mob_spells, end_mob_spells, lay_on_mob, poison_mobs};
pub(crate) use stagger::stagger_mob;
pub(crate) use stairs_taken::StairsTaken;
pub(super) use sync::{in_hall, sync};
pub(crate) use tell::Redrawn;
pub(crate) use watching::watched_warily;
#[cfg(test)]
pub(crate) use wild::at_a_farm;
pub(crate) use wild::{WildAreas, keep_wild_areas, one_map};
#[cfg(test)]
pub(crate) use wound::is_wounded;
pub(crate) use wound::wound_mob;

/// How long a level nobody is on stays in use.
const KEPT_FOR: Duration = Duration::from_secs(60);

/// How near a mob going up to someone friendly stops.
const FRIENDLY_GAP: i64 = 2;
/// How near one running at someone stops, until there is combat.
const ATTACK_GAP: i64 = 1;
/// How many steps a mob wanders after losing someone, before going home.
const SETTLING_STEPS: u8 = 6;
/// How long going home may take, in ticks: past this it just gets there, once
/// nobody can see it.
const HOME_WITHIN: u64 = 1200;
/// What thinking with nothing to do costs: a straight step's worth.
const THINKING_COST: u32 = STRAIGHT_COST * SITE_SCALE;

/// Something on a level that isn't a player.
#[derive(Clone, Debug)]
pub(crate) struct Mob {
    pub id: Id,
    pub kind: CreatureKind,
    /// Rolled with it (`Spawn::gender`), for others to be told.
    pub gender: shared::gender::Gender,
    /// Rolled with it (`Spawn::alignment`): secret, never told to players.
    pub alignment: Option<shared::alignment::Alignment>,
    pub appearance: Appearance,
    /// The cell it thinks in: always the one under `spot` (`place`).
    pub position: (i64, i64),
    /// Where its body is, in units (240 a cell): the middle of its circle.
    pub spot: shared::spot::Spot,
    /// The way it faces (`facing.rs`): not saved.
    pub heading: shared::facing::Heading,
    /// Where it started, and goes back to.
    pub home: (i64, i64),
    pub doing: Doing,
    /// Who it has in its sights: a player or another creature it means to get
    /// close to as an enemy (`Doing::target`). Never told to players.
    pub target: Option<Id>,
    /// Which of its level's mobs it is.
    number: u32,
    /// What it remembers.
    memory: Memory,
    /// The level it belongs on, and the stairs back there, last taken last.
    home_level: u32,
    way_back: Vec<Hop>,
    energy: Energy,
    speed: u32,
    /// Its speed without spells (`chill.rs`: `speed` is this chilled, paced).
    own_speed: u32,
    /// Chilled by a spell: until when (`chill.rs`).
    chilled: Option<u64>,
    /// Spells' effects lying on it (`spells.rs`). Not saved.
    spells: MobSpells,
    /// What can be seen of what it wears (`regear`).
    shown: Vec<WornLook>,
    /// What it wears, for its armour where blows land (`combat::Fighter::worn`).
    worn: Vec<shared::item::Item>,
    /// How strong a trail it leaves, as a percentage.
    scent: u32,
    /// What it is like as rolled (`Spawn::attributes`), before what it wears.
    rolled: Attributes,
    /// What it is like, for fighting: `rolled` with what it wears'.
    attributes: Attributes,
    /// Every bonus from what it wears, for its most Health and Mana.
    bonuses: shared::bonus::Totals,
    /// Its Health: not saved, so a mob unloaded is whole again.
    vitals: Vitals,
    /// What it holds to fight with (`regear`).
    wielded: Wielded,
    fight: Fight,
    /// Who has harmed it lately, to share in killing it. Not saved.
    harmed_by: HarmedBy,
    /// Its last steps, so it doesn't pace back and forth. Not saved.
    pacing: Pacing,
    /// Developer tools: it does nothing, even when hit (Create Mob's Still).
    still: bool,
    /// A site's own mob about in the wilderness: the site whose first level
    /// keeps it (`home_level` 0), its `home` in wilderness cells.
    kept_in: Option<SiteId>,
    /// One of a wilderness block's own: its number may be any, so it says
    /// nothing of what made it (`made.rs`).
    wild: bool,
    escort: Option<Escortee>, // someone a quester escorts (`escortee`): never kept
    /// A character's companion (`companion`): never kept, on its owner's side.
    companion: Option<companion::Tie>,
    /// One of a dark gate's void guards (`guards`): the gate keeps it, no save.
    guard: Option<guards::GateGuard>,
    /// One of The Way Inn's folk (`sites::inn::folk`): never kept, a friend, minded by it.
    pub(crate) inn: Option<crate::sites::inn::InnRole>,
    /// A named mob's name and occupation, told with its look (the inn's staff).
    pub(crate) title: Option<shared::mob::MobTitle>,
    /// A void creature (`Spawn::void`), told with its look and its body's.
    pub(crate) void: bool,
    /// A boss, a quest's or not (`Spawn::boss`): more Health, and an edge to its bar.
    boss: Option<shared::mob::BossRank>,
    /// Seen by this player (entity id) alone: the innkeeper welcoming them.
    pub(crate) seen_by: Option<Id>,
    /// A kept animal (`Spawn::penned`): never through a gate or over a fence.
    penned: bool,
    /// Its wild pack or herd (`Spawn::band`): worked out, never saved.
    band: shared::behaviour::Band,
    /// How its race gets about (`choice::Ways`), from the server's behaviours.
    ways: Ways,
    /// Its choices as last scored (`choice`), for Inspect. Not saved.
    scores: Scores,
    /// The mobs on its level it would fight, and its prey (`foes::Foes`).
    foes: foes::Foes,
    /// Unaware, Alert or Aware (`alert.rs`). Not saved.
    wariness: shared::alertness::Wariness,
    /// A bag it couldn't get to, and until when it passes it over (`desire.rs`).
    passed_over: Option<(shared::spot::Spot, u64)>,
    /// What it shoots with, if anything (`archer`).
    archery: Option<archer::Archery>,
    /// When it thinks next, and what woke it (`think`). Not saved.
    think: think::Think,
    /// Its hive and caste (`brain`): none yet, no hive creature exists. Not saved.
    hive: Option<brain::HiveMember>,
    /// Its own size, a split ooze's or slime's half (`split.rs`). Not saved.
    own_size: Option<shared::creature::Size>,
    /// A flyer's height (`flight.rs`). Not saved.
    wings: Option<flight::Wings>,
}

/// The mobs of one level, and how long nobody has been there.
#[derive(Debug)]
pub(crate) struct Population {
    pub(crate) mobs: Vec<Mob>,
    /// Its shape, to find ways about.
    level: Level,
    /// Where its stairs are, which new mobs keep away from.
    stairs: Vec<(i64, i64)>,
    /// Its ground's shape (`None` where flat), for 3D distances (`combat::Body::on`).
    relief: Option<shared::relief::Relief>,
    /// For opening doors on the way, a site level's (not the wilderness's).
    doors: Option<MobDoors>,
    /// Who is due to act (tick, mob); one at rest isn't here, so costs nothing.
    due: BTreeSet<(u64, Id)>,
    /// How many of its mobs are on other levels, so it must stay for their return.
    away: u32,
    empty_since: Option<Instant>,
    /// Everyone's scent marks on it.
    scents: Scents,
    /// Where each player on it was last tick and how strongly they smell (scent).
    last_at: BTreeMap<Id, ((i64, i64), u32)>,
    /// Noises made since its mobs last ran (doors, spells: `noise::make_noise`;
    /// alarm calls, by whom: `curious::call_out`).
    noises: Vec<noise::Made>,
    /// Sounds by key made since (`heard::make_sound`), only for players.
    sounds: Vec<heard::Keyed>,
    /// Its hives' shared records (`brain`). Never saved.
    hives: brain::Hives,
}

#[cfg(test)]
mod alert_tests;
#[cfg(test)]
mod bandit_tests;
#[cfg(test)]
mod bestiary_gear_tests;
#[cfg(test)]
mod blunt_gear_tests;
#[cfg(test)]
mod calm_tests;
#[cfg(test)]
mod coils_tests;
#[cfg(test)]
mod dev_mob_tests;
#[cfg(test)]
mod doors_tests;
#[cfg(test)]
mod feeling_shown_tests;
#[cfg(test)]
mod harmed_tests;
#[cfg(test)]
mod health_seen_tests;
#[cfg(test)]
mod mob_fights_tests;
#[cfg(test)]
mod quest_mobs_tests;
#[cfg(test)]
mod shield_gear_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod timid_tests;
#[cfg(test)]
mod venom_tests;
