//! Fights' sounds as the player sees them (sound effects plan PR 5): swings,
//! draws and loosing by what is held, hits by the way they harmed and what
//! they met, shields stopping shots, blows reaching nobody, criticals, deaths
//! and shots landing. Each a noise where it was made, heard by the hearing
//! rule (the player and their own companions and group members near) and
//! marked; keys in `combat_keys.rs`.

use bevy::prelude::*;
use shared::id::Id;
use shared::noise::{Noise, Source};
use shared::protection::guards_at;
use shared::protocol::{ServerMessage, ShotNews};
use shared::sheet::Attributes;
use shared::spot::Spot;

use crate::common::wield::Wield;
use crate::common::{Other, SoundCue, SpotPosition, TokenModel};
use crate::connection::FromServer;
use crate::inventory::Carried;
use crate::player::Player;

use super::combat_keys::{Met, hit_keys, landed_keys, loose_key, start_key};
use super::own_steps::cells_of;

/// Those in sight: where each stands and what they hold.
pub(super) type Fighters<'w, 's> = Query<
    'w,
    's,
    (
        &'static SpotPosition,
        Option<&'static Other>,
        Has<Player>,
        Option<&'static TokenModel>,
    ),
>;

/// Where someone in sight stands, and what they hold: the player (`None`)
/// or the one seen with that id.
pub(super) fn fighter(who: Option<Id>, fighters: &Fighters) -> Option<(Spot, Vec<Wield>)> {
    (fighters.iter())
        .find(|(_, other, player, _)| match who {
            None => *player,
            Some(id) => other.is_some_and(|other| other.id == id),
        })
        .map(|(at, _, _, model)| {
            let held = model.map(|model| model.0.held.clone()).unwrap_or_default();
            (at.0, held)
        })
}

/// A noise of `source` with `key` at `at`, by the hearing rule.
pub(super) fn noise_cue(key: impl Into<String>, source: Source, at: Spot) -> SoundCue {
    SoundCue::noise(key, cells_of(at), Noise::new(source, at).loudness)
}

/// What the player's own armour over the place a blow landed sounds like
/// (the outermost piece there); what others wear isn't known as items, so
/// a blow on them is heard by the way it harmed alone (`Met::Unknown`).
fn met_on_player(carried: &Carried, struck: Option<shared::combat::Struck>) -> Met {
    let Some(struck) = struck else {
        return Met::Flesh;
    };
    let guards = guards_at(
        &carried.0.worn,
        struck.part.location(),
        &Attributes::default(),
    );
    Met::of(
        guards
            .iter()
            .find(|guard| guard.cover > 0)
            .map(|guard| guard.hardness),
    )
}

/// Plays each fighting sound the server's news makes.
pub(super) fn take_combat(
    mut from_server: MessageReader<FromServer>,
    fighters: Fighters,
    carried: Res<Carried>,
    mut cues: MessageWriter<SoundCue>,
) {
    for FromServer(message) in from_server.read() {
        for cue in combat_cues(message, &fighters, &carried) {
            cues.write(cue);
        }
    }
}

/// The cues one message makes.
fn combat_cues(message: &ServerMessage, fighters: &Fighters, carried: &Carried) -> Vec<SoundCue> {
    let blow = |key: String, at: Spot| noise_cue(key, Source::Blow, at);
    match message {
        &ServerMessage::AbilityStarted { who, ability, .. } => fighter(who, fighters)
            .and_then(|(at, held)| Some(blow(start_key(ability, &held)?, at)))
            .into_iter()
            .collect(),
        ServerMessage::AbilityLanded { target, landed, .. } => {
            let met = match landed {
                shared::protocol::Landed::Hit { struck, .. } if target.is_none() => {
                    met_on_player(carried, *struck)
                }
                _ => Met::Unknown,
            };
            let Some((at, _)) = fighter(*target, fighters) else {
                return Vec::new();
            };
            let keys = landed_keys(landed, met);
            keys.into_iter().map(|key| blow(key, at)).collect()
        }
        &ServerMessage::Harmed {
            id,
            harm,
            struck,
            critical,
            kind,
            ..
        } => match fighter(Some(id), fighters) {
            Some((at, _)) => {
                let nothing = harm == shared::vitals::Points::ZERO;
                let keys = hit_keys(nothing, struck, critical, kind, Met::Unknown);
                keys.into_iter().map(|key| blow(key, at)).collect()
            }
            None => Vec::new(),
        },
        &ServerMessage::EntityGone { id, died: true } => fighter(Some(id), fighters)
            .map(|(at, _)| noise_cue("creature.death", Source::Impact, at))
            .into_iter()
            .collect(),
        ServerMessage::Killed { .. } => vec![SoundCue::plain("combat.killed")],
        ServerMessage::Shot(news) => shot_cues(news, fighters),
        _ => Vec::new(),
    }
}

/// A shot's sounds: loosed where the shooter stands (by what they hold),
/// landing on the ground (`combat.shot.land`, `.shatter` with nothing left),
/// a net or lasso catching someone. Meeting someone sounds as their hit.
fn shot_cues(news: &ShotNews, fighters: &Fighters) -> Vec<SoundCue> {
    let cue = match news {
        ShotNews::Flying { flight, .. } => {
            // The shooter stands where it left (the player's own id isn't
            // kept): what the nearest within a cell holds.
            let held = shooter_at(flight.from, fighters).unwrap_or_default();
            noise_cue(loose_key(&held), Source::Shot, flight.from)
        }
        ShotNews::Landed {
            at, on: None, left, ..
        } => {
            let key = if *left {
                "combat.shot.land"
            } else {
                "combat.shot.land.shatter"
            };
            noise_cue(key, Source::Impact, *at)
        }
        ShotNews::Landed { .. } => return Vec::new(),
        ShotNews::Holds { on, .. } => match fighter(Some(*on), fighters) {
            Some((at, _)) => noise_cue("combat.shot.holds", Source::Impact, at),
            None => return Vec::new(),
        },
    };
    vec![cue]
}

/// What the one standing nearest `at`, within a cell, holds.
fn shooter_at(at: Spot, fighters: &Fighters) -> Option<Vec<Wield>> {
    let span = shared::spot::CELL_SPAN;
    (fighters.iter())
        .map(|(spot, _, _, model)| {
            let (dx, dy) = (spot.0.x - at.x, spot.0.y - at.y);
            (dx * dx + dy * dy, model)
        })
        .filter(|(distance, _)| *distance <= span * span)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, model)| model.map(|model| model.0.held.clone()).unwrap_or_default())
}
