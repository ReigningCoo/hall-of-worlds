//! What a player is told of someone they see.

use serde::{Deserialize, Serialize};

use crate::creature::CreatureKind;
use crate::gender::Gender;
use crate::id::Id;
use crate::sheet::{Appearance, Feeling};
use crate::wear::WornLook;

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
    pub rank: Option<super::BossRank>,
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
    pub title: Option<super::MobTitle>,
    /// A size of its own, drawn and standing at it, instead of its kind's: a
    /// half of a split ooze or slime (`split_size`). `None` for everyone else.
    pub size: Option<crate::creature::Size>,
    /// How high it flies (`flight`); `None` for anyone who doesn't. A change
    /// is told by `ServerMessage::Flight`.
    pub flight: Option<crate::flight::Flight>,
    /// Asleep (`hoard::hoards`), drawn curled up. A change is told by
    /// `ServerMessage::Asleep`.
    pub asleep: bool,
    /// It holds someone in its coils now (`CreatureKind::constricts`), for its model to be
    /// drawn round them; told after a change by `ServerMessage::Gripping`.
    pub gripping: bool,
    /// A companion (`shared::companion`): whose, what kind, and whether it is
    /// knocked out. A change is told by sending the look again. `None` for
    /// everyone else.
    pub companion: Option<crate::companion::CompanionLook>,
    /// How hurt it is as it is told, for its health bar; what harms and heals
    /// it from then on is told as it happens.
    pub health: super::HealthSeen,
}

/// What everyone sees of a quest boss (`quest::boss_of`, `quest::boss_tier`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BossLook {
    pub boss: crate::story::Boss,
    pub tier: crate::item::Quality,
}
