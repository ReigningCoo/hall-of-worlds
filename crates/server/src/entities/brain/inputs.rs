//! `Inputs`: what a brain is told at each think, every one a whole number
//! from 0 to 1000, in a fixed order (`NAMES`) the weights are trained for.

use shared::behaviour::BehaviourDef;
use shared::sheet::Attribute;
use shared::vitals::Vital;

use super::super::Mob;
use super::super::colony::Goal;
use super::Facts;
use super::hive::HiveRecord;
use super::personality::{FULL, Personality, cunning};
use crate::combat::health_left;
use shared::behaviour::Caste;

/// How many inputs a brain takes.
pub(crate) const INPUTS: usize = 49;

/// Every input's name, in order: the debug view shows them, and a weights
/// file is refused unless it was trained for this many.
#[cfg(any(test, feature = "debug-api"))]
pub(crate) const NAMES: [&str; INPUTS] = [
    "bias",
    "aggression",
    "courage",
    "curiosity",
    "wander",
    "cohesion",
    "guarding",
    "desire",
    "fears fire",
    "hunts",
    "strength",
    "agility",
    "toughness",
    "intellect",
    "perception",
    "will",
    "presence",
    "empathy",
    "aura",
    "health",
    "mana",
    "can shoot",
    "ammo",
    "healing potions",
    "caster",
    "enemies",
    "friends",
    "enemy near",
    "spread",
    "cornered",
    "hurt friend",
    "spelled friend",
    "has target",
    "boldness",
    "patience",
    "greed",
    "sociability",
    "spite",
    "cunning",
    "in a hive",
    "hive near",
    "queen lives",
    "hive alarm",
    "worker",
    "soldier",
    "scout",
    "goal defend",
    "goal forage",
    "goal expand",
];

/// A brain's inputs for one think.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Inputs(pub [i16; INPUTS]);

/// What a mob is like that `Inputs::of` reads, beyond the mob itself.
pub(crate) struct Reading<'a> {
    pub def: &'a BehaviourDef,
    pub facts: Facts,
    pub hive: Option<&'a HiveRecord>,
    /// Whether it knows spells (`MobMagic`).
    pub caster: bool,
    pub tick: u64,
}

impl Inputs {
    /// What `mob` is told, as `reading` finds it.
    pub(crate) fn of(mob: &Mob, reading: &Reading) -> Self {
        let Reading {
            def,
            facts,
            hive,
            caster,
            tick,
        } = *reading;
        let drive = |value: u8| i32::from(value.min(100)) * 10;
        let flag = |on: bool| if on { 1000 } else { 0 };
        let attribute = |which: Attribute| i32::from(mob.attributes.get(which)) * 5;
        let limits = mob.limits();
        let mana = match limits.mana {
            0 => 0,
            most => {
                let left = mob.vitals.at(Vital::Mana, limits, tick).milli();
                (u64::from(left) / u64::from(most)) as i32
            }
        };
        let ammo = (mob.archery.as_ref()).and_then(|archery| archery.shoots().map(|(_, n)| n));
        let healing = (mob.fight.drink.potions.iter())
            .filter(|potion| potion.helps(shared::herb::Stat::Health).is_some())
            .map(|potion| potion.count)
            .sum::<u32>();
        let me = Personality::of(mob.id);
        let caste = mob.hive.map(|member| member.caste);
        let goal = mob.think.orders.map(|orders| orders.goal);
        let near = hive.map_or(0, |record| record.near(mob.position) as i32);
        let d = def.drives;
        let values: [i32; INPUTS] = [
            1000,
            drive(d.aggression),
            drive(d.courage),
            drive(d.curiosity),
            drive(d.wander),
            drive(d.cohesion),
            drive(d.guarding),
            drive(d.desire),
            flag(def.fears_fire),
            flag(!def.hunts.is_empty()),
            attribute(Attribute::Strength),
            attribute(Attribute::Agility),
            attribute(Attribute::Toughness),
            attribute(Attribute::Intellect),
            attribute(Attribute::Perception),
            attribute(Attribute::Will),
            attribute(Attribute::Presence),
            attribute(Attribute::Empathy),
            attribute(Attribute::Aura),
            i32::from(health_left(&mob.vitals, limits, tick)),
            mana,
            flag(mob.archery.as_ref().is_some_and(|archery| archery.ready())),
            ammo.map_or(0, |left| left as i32 * 50),
            healing as i32 * 250,
            flag(caster),
            facts.enemies * 200,
            facts.friends * 200,
            facts
                .nearest_enemy
                .map_or(0, |apart| 1000 - apart as i32 * 100),
            facts.spread as i32 * 100,
            flag(facts.cornered),
            flag(facts.hurt_friend),
            flag(facts.spelled_friend),
            flag(mob.target.is_some()),
            i32::from(me.boldness),
            i32::from(me.patience),
            i32::from(me.greed),
            i32::from(me.sociability),
            i32::from(me.spite),
            i32::from(cunning(mob.id)),
            flag(caste.is_some()),
            near * 100,
            flag(hive.is_some_and(|record| record.queen)),
            flag(hive.is_some_and(|record| record.alarm.is_some())),
            flag(caste == Some(Caste::Worker)),
            flag(caste == Some(Caste::Soldier)),
            flag(caste == Some(Caste::Scout)),
            flag(matches!(
                goal,
                Some(Goal::Defend { .. } | Goal::Alarm { .. })
            )),
            flag(matches!(goal, Some(Goal::Forage { .. }))),
            flag(matches!(goal, Some(Goal::Expand { .. }))),
        ];
        Self(values.map(|value| value.clamp(0, i32::from(FULL)) as i16))
    }
}
