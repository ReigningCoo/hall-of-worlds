//! Who guards a dark gate on its planet's side (endgame): void creatures of
//! one kind, a boss and mostly a group, more of them the more players come.
//! They all stand to one side of the gate watching outwards, so there is a
//! way round behind them for anyone who sneaks. The server makes them; which
//! they are comes from its secret (`DarkGates::guards`).

mod posts;

use crate::companion::CompanionKind;
use crate::creature::CreatureKind;
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::facing::Heading;
use crate::item::Quality;
use crate::mob::{BossRank, Spawn, spawn_in_band};
use crate::rng::Seed;

pub use posts::FURTHEST_POST;

/// How long relighting a gate takes, unhurt and without moving (Claude).
pub const RELIGHT_TICKS: u64 = 10 * ACTION_TICKS_PER_SECOND as u64;
/// How near a gate's cell it is relit from, in cells.
pub const RELIGHT_REACH: i64 = 1;
/// How long after one falls before it may come out of the gate again.
pub const GUARD_RETURNS_TICKS: u64 = 10 * 60 * ACTION_TICKS_PER_SECOND as u64;
/// How far from its post a guard goes after anyone, in cells.
pub const GUARD_LEASH: i64 = 24;
/// How far once one of them has been harmed, so that nobody shoots them from
/// just outside it for nothing.
pub const ROUSED_LEASH: i64 = 48;
/// Going into the wilderness by a dark gate arrives this many cells off it:
/// further than any guard sees from its post.
pub const ARRIVE_FROM_GATE: i64 = 30;

/// What a player counts for as fights scale, in quarters of a player (owner).
pub const PLAYER_QUARTERS: u32 = 4;
/// The most that stand with a boss.
const MOST_FOLLOWERS: u32 = 10;

/// Kinds that come as a group (Claude): peoples and pack beasts. Jackals and
/// lynxes are left out, as they only run from a fight.
const GROUPS: [CreatureKind; 11] = [
    CreatureKind::Human,
    CreatureKind::Elf,
    CreatureKind::Dwarf,
    CreatureKind::Halfling,
    CreatureKind::Goblin,
    CreatureKind::Kobold,
    CreatureKind::Orc,
    CreatureKind::Lizardfolk,
    CreatureKind::Wolf,
    CreatureKind::WildDog,
    CreatureKind::Hyena,
];
/// Kinds whose boss stands alone against one player (Claude).
const LONERS: [CreatureKind; 5] = [
    CreatureKind::Bear,
    CreatureKind::Boar,
    CreatureKind::Leopard,
    CreatureKind::Tiger,
    CreatureKind::Minotaur,
];
/// One gate in this many has a loner ("most with a group": owner).
const LONER_ONE_IN: u64 = 4;

/// What a companion counts for, in quarters of a player (owner: a pet half,
/// a hireling three quarters). Someone escorted is no help, so nothing.
pub fn companion_quarters(kind: CompanionKind) -> u32 {
    match kind {
        CompanionKind::Pet => 2,
        CompanionKind::Hireling => 3,
        CompanionKind::Escort => 0,
    }
}

/// The guards of one gate for as long as it is dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guards {
    seed: Seed,
    pub kind: CreatureKind,
    /// Its boss stands alone against one player.
    pub loner: bool,
    /// The way they watch from the gate, in sixteenths of a turn from east.
    watch: usize,
}

impl Guards {
    /// Those rolled from `seed`, which must be secret.
    pub(super) fn new(seed: Seed) -> Self {
        let roll = |what: i64| seed.at(&[what]);
        let loner = roll(0).is_multiple_of(LONER_ONE_IN);
        let kinds: &[CreatureKind] = if loner { &LONERS } else { &GROUPS };
        Self {
            seed,
            kind: kinds[(roll(1) % kinds.len() as u64) as usize],
            loner,
            watch: (roll(2) % posts::WAYS as u64) as usize,
        }
    }

    /// How many there are, the boss included, against this many quarters of a
    /// player.
    pub fn count(self, quarters: u32) -> u32 {
        let followers = match self.loner {
            true => quarters.saturating_sub(PLAYER_QUARTERS),
            false => quarters,
        }
        .saturating_mul(3)
            / 8;
        1 + followers.min(MOST_FOLLOWERS)
    }

    /// Where guard `slot` stands (0 is the boss), in cells from the gate's,
    /// and the way it watches.
    pub fn post(self, slot: u32) -> ((i64, i64), Heading) {
        posts::post(self.watch, slot)
    }

    /// Guard `slot` at `position`: a boss harder the more it faces, all void,
    /// with nothing to shoot, drink or spend, as nothing they have is left.
    pub fn spawn(self, slot: u32, quarters: u32, position: (i64, i64)) -> Spawn {
        let member = crate::behaviour::Member {
            kind: self.kind,
            band: crate::behaviour::Band(self.seed.derive("band").value()),
        };
        let mut spawn = spawn_in_band(self.seed, member, slot, position);
        spawn.void = true;
        spawn.alignment = None;
        spawn.coins = 0;
        spawn.gear.retain(|(item, _)| {
            item.ranged_family().is_none()
                && !item.is_ammo()
                && !item.is_ammo_holder()
                && *item != crate::item::ItemKind::Bottle
        });
        if slot == 0 {
            spawn.make_boss(BossRank::Silver, boss_tier(quarters));
        }
        spawn
    }
}

/// How hard a boss is against this many quarters of a player.
fn boss_tier(quarters: u32) -> Quality {
    match quarters / PLAYER_QUARTERS {
        0 | 1 => Quality::Common,
        2 | 3 => Quality::Uncommon,
        _ => Quality::Rare,
    }
}

#[cfg(test)]
mod tests;
