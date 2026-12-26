//! Who is on a site level to begin with: worked out from the site's secret seed,
//! apart from the level's shape, so adding or changing mobs moves no walls and
//! changes no generator version. See `docs/context/shared/mob.md`.

use serde::{Deserialize, Serialize};

use crate::alignment::Alignment;
use crate::behaviour::{Band, Member};
use crate::creature::CreatureKind;
use crate::dungeon::{Cell, Level};
use crate::gender::Gender;
use crate::id::Id;
use crate::item::{ItemKind, Quality};
use crate::rng::Seed;
use crate::sheet::{Appearance, Attributes, Build, Feeling};
use crate::wear::WornLook;

mod blobs;
mod boss;
mod camp;
mod caught;
mod chosen;
mod family;
mod gear;
mod hands;
mod health_seen;
mod herd;
mod hive;
mod kept;
mod lairs;
mod looks;
mod memory;
mod natives;
mod outlaw_gear;
mod potion_gear;
mod purse;
mod raid;
mod ranged_gear;
mod roster;
mod scent;
mod shield_gear;
mod swimmers;
mod title;
mod trail;
mod wild;
mod wild_den;
mod wild_looks;
mod wild_prey;
mod wild_shares;
pub use blobs::{HALF_HEALTH_PERCENT, half_health, kind_footing, split_size, splits_when_cut};
pub use boss::{BOSS_ATTRIBUTES, BossRank, TIER_ATTRIBUTES, boss_attributes};
pub use camp::{CAMP_BANDITS, CAMP_MAGES, camp_band, camp_bandits};
pub use caught::{small_game, wild_body};
pub use chosen::{chosen_spawns, spawn_at, spawn_in_band};
#[cfg(test)]
use gear::gear_of;
#[cfg(test)]
use gear::roll_gear;
use gear::roll_member_gear;
pub use hands::{GearHands, gear_hands, suits_hands};
pub use health_seen::HealthSeen;
pub use hive::{HIVE_NUMBERS, InHive, hive_spawns};
pub use kept::site_spawns;
pub use lairs::{Floor, Lair, who_lives_in};
use looks::looks;
pub use memory::{
    Event, FIRST_HARM_OPINION, GIFT_OPINION, Memory, Regard, TRESPASS_FORGOTTEN_AFTER,
};
pub use potion_gear::give_mob_potion;
#[cfg(test)]
use purse::roll_coins;
use purse::roll_member_coins;
pub use raid::{
    AMBUSH_BY_ROAD_PERCENT, AMBUSH_OFF_ROAD_PERCENT, Near, RAID_REACH, Raid, raid_near,
};
pub use ranged_gear::mob_ammo;
pub use roster::{ROSTER_MIN, Roster};
pub use scent::{BASE_SCENT, MOST_SCENT, SCENT_KEPT_FOR, can_smell, scent_strength, smells_for};
pub use shield_gear::{give_any_shield, give_mob_shield};
pub use title::{MobTitle, Occupation};
pub use trail::{TRAIL_LONGEST, TRAIL_SHORTEST, wild_trail};
pub use wild::{Habitat, wild_mob_id, wild_spawns};

/// Marks these hashes as being for mobs, apart from anything else from the seed.
const PURPOSE: i64 = 0x006d_6f62;

/// One walkable cell in this many has a mob.
const CELLS_PER_MOB: usize = 60;
const MOST_MOBS: usize = 12;
const MOST_BEGGARS: usize = 3;
/// How far from any stairs a mob starts, in cells: nobody arrives beside one.
const FROM_STAIRS: i64 = 6;
/// How many places are tried for each.
const TRIES: i64 = 16;
/// The roll a mob's attributes come from, apart from its place, look and gear.
const ATTRIBUTE_ROLL: i64 = 2000;
/// Which roll of a mob's own is its gender's (`Gender::rolled`).
const GENDER_ROLL: i64 = 2001;
/// Which roll of a mob's own is its alignment's (`Alignment::rolled`).
const ALIGNMENT_ROLL: i64 = 2002;

/// One of a level's mobs, as generated. Serde for Saved Areas
/// (`saved_area::AreaMob`), every field defaulted so a hand-written one can
/// name only its kind and place.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spawn {
    /// Which of the level's mobs it is: what its id is saved against.
    pub number: u32,
    pub kind: CreatureKind,
    pub position: (i64, i64),
    pub appearance: Appearance,
    /// Rolled from its own hash: 45% Male, 45% Female, 10% Neutral.
    pub gender: Gender,
    /// Rolled from its own hash about its kind's leaning; `None` for an animal.
    pub alignment: Option<Alignment>,
    /// Rolled near its kind's medians, with its kind's and gender's bonuses.
    pub attributes: Attributes,
    /// What it starts with, innermost clothes first: it wears what it can.
    pub gear: Vec<(ItemKind, Option<Quality>)>,
    /// The money it starts with, in copper, which it carries as the fewest coins.
    pub coins: u64,
    /// A kept animal in a pen or pasture (`site_spawns`): it never goes
    /// through a gate or over a fence.
    pub penned: bool,
    /// The band it belongs to (`shared::behaviour`): its wild pack or herd, or
    /// on a site every one of its race there.
    pub band: Band,
    /// The hive it belongs to, with its caste and breed (`hive_spawns`);
    /// `None` for anything not living in a hive.
    pub hive: Option<InHive>,
    /// A size of its own instead of its kind's (`creature::Size`): a half of
    /// a split ooze or slime (`split_size`). `None` for everyone else.
    pub size: Option<crate::creature::Size>,
    /// A void creature (`docs/context/endgame.md`): drawn jet black with a
    /// skin of stars, and nothing else different about it.
    pub void: bool,
    /// A boss (`boss`), a quest's or not: its Health is raised by it, its
    /// attributes are already (`make_boss`). `None` for everyone else.
    pub boss: Option<BossRank>,
}

/// How near someone must be to give something, in cells.
pub const GIVE_REACH: i64 = 2;

/// The mobs of a site's level (`lair`: the kind of site, which level and its
/// planet's roster: `lairs`). The same every time for the same seed. A town
/// has a few beggars for now. Never on furniture.
pub fn spawns(seed: Seed, lair: Lair, level: &Level, stairs: &[(i64, i64)]) -> Vec<Spawn> {
    let (index, site) = (lair.floor.index, lair.site);
    let (min_x, min_y, width, height) = level.bounds();
    let is_home = |x: i64, y: i64| {
        let far_from_stairs = stairs
            .iter()
            .all(|s| (s.0 - x).abs().max((s.1 - y).abs()) >= FROM_STAIRS);
        level.is_walkable(x, y)
            && level.cell(x, y) != Cell::Ground
            && level.furniture_at(x, y).is_none()
            && far_from_stairs
    };
    let cells = (min_y..min_y + height)
        .flat_map(|y| (min_x..min_x + width).map(move |x| (x, y)))
        .filter(|&(x, y)| is_home(x, y))
        .count();
    // Towns are huge, and only have a few people in the street so far.
    let most = if site.is_town() {
        MOST_BEGGARS
    } else {
        MOST_MOBS
    };
    let wanted = (cells / CELLS_PER_MOB).min(most);
    let lives_here = lair.dwellers();
    let total: u64 = lives_here.iter().map(|&(_, (_, share))| share).sum();
    let mut mobs: Vec<Spawn> = Vec::new();
    for number in 0..wanted as u32 {
        let roll = |what: i64| seed.at(&[PURPOSE, index as i64, number as i64, what]);
        let spot = (0..TRIES).find_map(|attempt| {
            let x = min_x + (roll(attempt * 2) % width as u64) as i64;
            let y = min_y + (roll(attempt * 2 + 1) % height as u64) as i64;
            let free = mobs.iter().all(|mob| mob.position != (x, y));
            (is_home(x, y) && free).then_some((x, y))
        });
        // A number stays with its mob, gaps or not, so none is shuffled along.
        let Some(position) = spot else {
            continue;
        };
        let mut left = roll(TRIES * 2) % total.max(1);
        let (kind, placed) = lives_here
            .iter()
            .find(|&&(_, (_, share))| {
                let here = left < share;
                left = left.saturating_sub(share);
                here
            })
            .map_or(
                (lives_here[0].0, lives_here[0].1.0),
                |&(kind, (placed, _))| (kind, placed),
            );
        // A placed band (bandits) is its own band on the site.
        let band = match placed {
            Some(key) => Band::placed(seed, key),
            None => Band::of_site(seed, kind),
        };
        let member = Member { kind, band };
        let gender = Gender::rolled(roll(GENDER_ROLL));
        mobs.push(Spawn {
            number,
            kind,
            position,
            appearance: looks(&roll, kind, gender).fitted(kind, gender),
            gender,
            alignment: Alignment::rolled_for(member, roll(ALIGNMENT_ROLL)),
            attributes: Attributes::for_kind(
                kind,
                gender,
                &Build::rolled(&mut Seed::new(roll(ATTRIBUTE_ROLL)).rng()),
            ),
            gear: roll_member_gear(&roll, member),
            coins: roll_member_coins(&roll, member),
            penned: false,
            void: false,
            boss: None,
            band,
            hive: None,
            size: None,
        });
    }
    mobs
}

/// What a player is told about something on the map they can see: never stats.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityLook {
    pub id: Id,
    pub kind: CreatureKind,
    /// Its gender, for words about it (pronouns, later).
    pub gender: Gender,
    /// Another player's character's name; `None` for a mob, which goes by
    /// its kind.
    pub name: Option<String>,
    pub appearance: Appearance,
    /// How it feels about the player being told.
    pub feeling: Feeling,
    /// Where it is, in the map's measure (`protocol::moves`).
    pub x: i64,
    pub y: i64,
    /// What can be seen of what it wears, innermost first, for its picture.
    pub worn: Vec<WornLook>,
    /// Another player's character shown as a marked role
    /// (`role::is_marked`): its badge, for the mark before its name.
    pub mark: Option<crate::role::RoleBadge>,
    /// The way it faces (`facing`).
    pub heading: crate::facing::Heading,
    /// A quest boss: who it is (its name, worded as "Grukk the Foul") and its
    /// tier, a quality, which it glows in (owner). `None` for anyone else.
    pub boss: Option<BossLook>,
    /// Any boss, a quest's or not: its health bar's edge (owner). `None` for
    /// everyone else.
    pub rank: Option<BossRank>,
    /// A void creature (`Spawn::void`), drawn jet black with a skin of stars.
    pub void: bool,
    /// Its stage of life (`livestock::stage_of`), for its body: grown for
    /// players and anyone not in the livestock table.
    pub stage: crate::livestock::Stage,
    /// How far its light reaches, in cells: a player's `Inventory::light_reach`
    /// (`shared::lantern`); 0 for mobs, which carry none (no darkness rule yet).
    pub light: u32,
    /// A player set never to trade (`trade::TradingSetting::Never`), shown
    /// greyed out in the trade window's list; `false` for everyone else.
    pub never_trades: bool,
    /// A player sneaking (`Ability::Sneak`), shown crouching; mobs never sneak.
    /// A change is told by `ServerMessage::Sneaking`.
    pub sneaking: bool,
    /// A named mob's name and occupation ("Mara Tull, cook": the inn's
    /// staff); `None` for players and every other mob.
    pub title: Option<MobTitle>,
    /// A size of its own, drawn and standing at it, instead of its kind's: a
    /// half of a split ooze or slime (`split_size`). `None` for everyone else.
    pub size: Option<crate::creature::Size>,
    /// How high it flies (`flight`); `None` for anyone who doesn't. A change
    /// is told by `ServerMessage::Flight`.
    pub flight: Option<crate::flight::Flight>,
    /// A companion (`shared::companion`): whose, what kind, and whether it is
    /// knocked out. A change is told by sending the look again. `None` for
    /// everyone else.
    pub companion: Option<crate::companion::CompanionLook>,
    /// How hurt it is as it is told, for its health bar; what harms and heals
    /// it from then on is told as it happens.
    pub health: HealthSeen,
}

/// What everyone sees of a quest boss (`quest::boss_of`, `quest::boss_tier`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BossLook {
    pub boss: crate::story::Boss,
    pub tier: crate::item::Quality,
}

#[cfg(test)]
mod bandit_tests;
#[cfg(test)]
mod blobs_tests;
#[cfg(test)]
mod tests;
