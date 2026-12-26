//! Spells' sounds as the player sees them (sound effects plan PR 5): a cast
//! begun where the caster stands, each where step by its kind
//! (`spell.where.beam`), a missile launched and landing, and each effect where
//! it lands, one sound an effect by its key as in language files
//! (`spell.fire`, `spell.cold` for Fire reversed, `spell.heal`); and a
//! creature's breath drawn and breathed out (`breath.fire`). Noises by
//! the hearing rule, marked.

use bevy::prelude::*;
use shared::breath::{BreathKind, WIND_UP_TICKS};
use shared::noise::Source;
use shared::protocol::{BreathNews, CastNews, MissileNews, ServerMessage, SpellNews};
use shared::spell::Look;
use shared::spot::Spot;

use crate::common::SoundCue;
use crate::connection::FromServer;

use super::combat::{Fighters, fighter, noise_cue};
use super::in_sight::InSight;

/// The sounds a spell's news makes, by key and where, and who cast it when
/// it is where they stand (`Some(None)` the player): what can be worked out
/// from the message alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum SpellSound {
    /// Made where the caster (`None` the player) stands.
    ByCaster(Option<shared::id::Id>, String),
    /// Made here.
    At(Spot, String),
}

/// What one message sounds like, if it is about spells.
pub(super) fn spell_sounds(message: &ServerMessage) -> Vec<SpellSound> {
    match message {
        ServerMessage::Cast(who, CastNews::Begun(_)) => {
            vec![SpellSound::ByCaster(*who, "spell.cast".to_owned())]
        }
        ServerMessage::Missile(MissileNews::Flying { path, look, .. }) => {
            vec![SpellSound::At(path.from, carrying("spell.missile", look))]
        }
        ServerMessage::Missile(MissileNews::Landed { at, .. }) => {
            vec![SpellSound::At(*at, "spell.missile.land".to_owned())]
        }
        ServerMessage::Spell(SpellNews::Where(shown)) => {
            let key = format!("spell.where.{}", shown.place.key());
            vec![SpellSound::At(shown.from, key)]
        }
        ServerMessage::Spell(SpellNews::Landed { on, look }) => match middle(on) {
            Some(at) => (look.iter())
                .map(|part| SpellSound::At(at, format!("spell.{}", part.key())))
                .collect(),
            None => Vec::new(),
        },
        // Only as it begins: one already half drawn, or put off, isn't new.
        ServerMessage::Breath(BreathNews::Begun { who, millis, .. })
            if u64::from(*millis) + 100 >= WIND_UP_TICKS * 50 =>
        {
            vec![SpellSound::ByCaster(Some(*who), "breath.drawn".to_owned())]
        }
        ServerMessage::Breath(BreathNews::Out { from, kind, .. }) => {
            vec![SpellSound::At(*from, breath_key(*kind))]
        }
        _ => Vec::new(),
    }
}

/// A breath's sound coming out, by its kind.
pub(super) fn breath_key(kind: BreathKind) -> String {
    format!("breath.{}", kind.name().to_lowercase())
}

/// `key` followed by the first effect a missile carries (`spell.missile.fire`),
/// or alone.
fn carrying(key: &str, look: &Look) -> String {
    match look.iter().next() {
        Some(part) => format!("{key}.{}", part.key()),
        None => key.to_owned(),
    }
}

/// The middle of the spots an effect landed on, so it sounds once.
fn middle(on: &[Spot]) -> Option<Spot> {
    let count = i64::try_from(on.len()).ok().filter(|count| *count > 0)?;
    let x = on.iter().map(|spot| spot.x).sum::<i64>() / count;
    let y = on.iter().map(|spot| spot.y).sum::<i64>() / count;
    Some(Spot { x, y })
}

/// Plays each spell's sounds made in sight.
pub(super) fn take_spells(
    mut from_server: MessageReader<FromServer>,
    fighters: Fighters,
    in_sight: InSight,
    mut cues: MessageWriter<SoundCue>,
) {
    for FromServer(message) in from_server.read() {
        for sound in spell_sounds(message) {
            let (at, key) = match sound {
                SpellSound::ByCaster(who, key) => match fighter(who, &fighters) {
                    Some((at, _)) => (at, key),
                    None => continue,
                },
                SpellSound::At(at, key) if in_sight.has(at) => (at, key),
                SpellSound::At(..) => continue,
            };
            cues.write(noise_cue(key, Source::Spell, at));
        }
    }
}
