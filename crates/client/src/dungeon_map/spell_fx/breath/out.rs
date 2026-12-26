//! A breath coming out: puffs blown from the mouth along the lines the server
//! gave across its cone, swelling as they go and stopping where walls stopped
//! them, for as long as the head is held out. Under Reduce Motion it is drawn
//! all at once where it reached, and fades.

use bevy::prelude::*;
use shared::breath::BreathKind;
use shared::id::Id;
use shared::protocol::{BreathNews, ServerMessage};
use shared::spot::Spot;

use super::super::super::CELL_SIZE;
use super::super::super::fixed_lights::MovingGlows;
use super::super::paint::Paint;
use super::super::place::spot_drawn;
use super::blown::{Puff, blow};
use super::sprite::Pictures;
use super::throat::ThroatMouths;
use super::{Looks, looks};
use crate::common::{DrawnGround, Preferences};
use crate::connection::FromServer;

/// How long puffs keep leaving the mouth, how often, and how many together.
const BLOWS: f32 = 0.75;
const EVERY: f32 = 0.045;
const TOGETHER: usize = 6;
/// How long each lasts, in seconds.
const LIFE: f32 = 0.6;
/// How long it is drawn for all at once (Reduce Motion), and in how many puffs
/// along each line.
const STILL: f32 = 1.1;
const ALONG: usize = 5;
/// How big a puff is at the end of a line this many cells long, as a share of
/// its length, and at least, in cells.
const WIDE: f32 = 0.26;
const LEAST: f32 = 0.3;
/// How high over the ground it goes at its far end, and leaves from when no
/// mouth is drawn, in cells.
const LOW: f32 = 0.45;
const HIGH: f32 = 0.9;

/// A breath coming out.
struct BreathOut {
    who: Id,
    kind: BreathKind,
    from: Spot,
    ends: Vec<Spot>,
    /// When it began, in `Time`'s seconds, and how many times puffs have left.
    since: Option<(f64, u32)>,
}

/// The breaths coming out now.
#[derive(Resource, Default)]
pub(crate) struct BreathsOut(Vec<BreathOut>);

/// Keeps `BreathsOut` as the server tells, forgetting them on another map.
pub(crate) fn take_breaths(
    mut from_server: MessageReader<FromServer>,
    mut breaths: ResMut<BreathsOut>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Breath(BreathNews::Out {
                who,
                kind,
                from,
                ends,
                ..
            }) if breaths.0.len() < 32 => breaths.0.push(BreathOut {
                who: *who,
                kind: *kind,
                from: *from,
                ends: ends.clone(),
                since: None,
            }),
            ServerMessage::Welcome { .. }
            | ServerMessage::EnterLevel { .. }
            | ServerMessage::EnterHall { .. }
            | ServerMessage::OnWorldMap { .. }
            | ServerMessage::Teleported { .. } => breaths.0.clear(),
            _ => {}
        }
    }
}

/// Where a puff `across` the cone (0 one edge, 1 the other) ends: between the
/// two lines it goes between.
fn end_at(ends: &[Vec3], across: f32) -> Option<Vec3> {
    let last = ends.len().checked_sub(1)?;
    let place = across.clamp(0.0, 1.0) * last as f32;
    let first = (place as usize).min(last);
    let next = (first + 1).min(last);
    Some(ends[first].lerp(ends[next], place - first as f32))
}

/// How big a puff is at the end of a line from `from` to `end`.
fn puff_size(from: Vec3, end: Vec3) -> f32 {
    (from.distance(end) * WIDE).max(LEAST * CELL_SIZE)
}

/// Draws the breaths coming out, and lights what is round them.
pub(crate) fn breathe_out(
    mut paint: Paint,
    mut breaths: ResMut<BreathsOut>,
    ground: Res<DrawnGround>,
    preferences: Res<Preferences>,
    mouths: ThroatMouths,
    mut lights: ResMut<MovingGlows>,
    pictures: Res<Pictures>,
) {
    let now = paint.now();
    let still = preferences.graphics.reduce_motion;
    breaths.0.retain_mut(|breath| {
        let looks = looks(breath.kind);
        let mouth = (mouths.of(breath.who)).unwrap_or(spot_drawn(&ground, breath.from, HIGH));
        let ends: Vec<Vec3> = (breath.ends.iter())
            .map(|&end| spot_drawn(&ground, end, LOW))
            .collect();
        let Some(middle) = end_at(&ends, 0.5) else {
            return false;
        };
        let (began, blown) = *breath.since.get_or_insert_with(|| {
            if still {
                draw_still(&mut paint, &pictures, mouth, &ends, &looks);
            }
            (now, 0)
        });
        let since = (now - began) as f32;
        let (long, fades) = match still {
            true => (STILL, 1.0 - since / STILL),
            false => (BLOWS + LIFE, ((BLOWS + LIFE - since) / LIFE).min(1.0)),
        };
        if since >= long {
            return false;
        }
        for along in [0.25, 0.6, 0.9] {
            let at = mouth.lerp(middle, along).xz();
            lights.0.push((at, looks.light.to_vec3() * fades));
        }
        // As many as are due, however slow the frames are.
        let due = ((since.min(BLOWS) / EVERY) as u32).saturating_add(1);
        for n in blown..if still { blown } else { due } {
            let ago = since - n as f32 * EVERY;
            if ago < LIFE {
                let puffs = spread(&mut paint, mouth, &ends);
                blow(&mut paint, &pictures, puffs, &looks, (ago, LIFE));
            }
        }
        breath.since = Some((began, due.max(blown)));
        true
    });
}

/// A few puffs leaving together, spread across the cone.
fn spread(paint: &mut Paint, mouth: Vec3, ends: &[Vec3]) -> Vec<Puff> {
    (0..TOGETHER)
        .filter_map(|n| {
            let across = (n as f32 + paint.random()) / TOGETHER as f32;
            let to = mouth.lerp(end_at(ends, across)?, 0.65 + 0.35 * paint.random());
            let size = puff_size(mouth, to) * (0.7 + 0.6 * paint.random());
            Some(Puff {
                from: mouth,
                to,
                size,
            })
        })
        .collect()
}

/// All of it at once, standing where it reached.
fn draw_still(paint: &mut Paint, pictures: &Pictures, mouth: Vec3, ends: &[Vec3], looks: &Looks) {
    for n in 1..=ALONG {
        let along = n as f32 / ALONG as f32;
        let puffs = (ends.iter())
            .map(|&end| {
                let at = mouth.lerp(end, along);
                Puff {
                    from: at,
                    to: at,
                    size: puff_size(mouth, end) * (0.3 + 0.7 * along),
                }
            })
            .collect();
        blow(paint, pictures, puffs, looks, (0.0, STILL));
    }
}

#[cfg(test)]
mod tests;
