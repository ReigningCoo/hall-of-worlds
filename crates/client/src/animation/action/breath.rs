//! Breathing (dragons plan PR 2): the head and neck drawn slowly back while a
//! breath is drawn, thrust out and held as it leaves, then let down. The same
//! under Reduce Motion, as it is what warns of it.

use bevy::prelude::*;
use shared::protocol::{BreathNews, ServerMessage};

use super::layer::Action;
use super::limb::trunk;
use super::melee::trunk_of;
use super::natural::between;
use crate::animation::gait::Body;
use crate::common::{Breathing, Other};
use crate::connection::FromServer;

/// How long it takes to thrust the head out, how long it holds it there, and
/// how long it takes to let it down (or to give a breath up), in seconds.
const THRUST: f32 = 0.15;
const HELD: f32 = 0.7;
const LET_DOWN: f32 = 0.35;

/// Keeps `Breathing` on whoever breathes in sight, from the server's news,
/// and takes it off once it is over.
pub(in crate::animation) fn take_breaths(
    mut commands: Commands,
    mut from_server: MessageReader<FromServer>,
    time: Res<Time>,
    mut others: Query<(Entity, &Other, Option<&mut Breathing>)>,
) {
    let now = time.elapsed_secs();
    for (entity, _, breathing) in &others {
        let over = breathing.is_some_and(|breath| breath_over(breath, now));
        if over {
            commands.entity(entity).remove::<Breathing>();
        }
    }
    for FromServer(message) in from_server.read() {
        let ServerMessage::Breath(news) = message else {
            continue;
        };
        let (BreathNews::Begun { who, .. } | BreathNews::Out { who, .. } | BreathNews::Over(who)) =
            news;
        let found = others.iter_mut().find(|(_, other, _)| other.id == *who);
        let Some((entity, _, was)) = found else {
            continue;
        };
        let drawing = was.filter(|breath| breath.drawing());
        match *news {
            BreathNews::Begun {
                kind,
                mouth,
                millis,
                ..
            } => {
                let due = now + millis as f32 / 1000.0;
                match drawing {
                    // Put off: the same breath, later.
                    Some(mut breath) => breath.due = due,
                    None => {
                        commands.entity(entity).try_insert(Breathing {
                            kind,
                            mouth,
                            began: now,
                            due,
                            out: None,
                            ended: None,
                        });
                    }
                }
            }
            BreathNews::Out { kind, mouth, .. } => match drawing {
                Some(mut breath) => breath.out = Some(now),
                None => {
                    commands.entity(entity).try_insert(Breathing {
                        kind,
                        mouth,
                        began: now,
                        due: now,
                        out: Some(now),
                        ended: None,
                    });
                }
            },
            BreathNews::Over(_) => {
                if let Some(mut breath) = drawing {
                    breath.ended = Some(now);
                }
            }
        }
    }
}

fn breath_over(breath: &Breathing, now: f32) -> bool {
    match (breath.out, breath.ended) {
        (Some(out), _) => now > out + THRUST + HELD + LET_DOWN,
        (None, Some(ended)) => now > ended + LET_DOWN,
        // The server never said: gone all the same.
        (None, None) => now > breath.due + 2.0,
    }
}

/// `breath` as the model shows it at `now`, and how much of it shows.
pub(in crate::animation) fn breath_pose(
    breath: &Breathing,
    now: f32,
    body: &Body,
    joints: usize,
) -> (Action, f32) {
    let (thrust, weight) = match (breath.out, breath.ended) {
        (Some(out), _) => {
            let since = now - out;
            let down = (since - THRUST - HELD) / LET_DOWN;
            let thrust = ease(since / THRUST);
            (thrust, 1.0 - ease(down))
        }
        (None, Some(ended)) => (0.0, 1.0 - ease((now - ended) / LET_DOWN)),
        // Quickly at first, so it is seen from the start.
        (None, None) => (0.0, ease(breath.drawn(now) * 2.0)),
    };
    let mut action = Action::new(joints, trunk_of(body));
    for &at in &body.necks {
        action.set(at, Quat::from_rotation_x(between(-0.75, 0.35, thrust)));
    }
    for &at in &body.heads {
        action.set(at, Quat::from_rotation_x(between(0.35, -0.2, thrust)));
    }
    action.trunk = trunk(shared::body::Side::Left, 0.0, between(-0.14, 0.08, thrust));
    action.lift = Vec3::Z * between(-0.12, 0.08, thrust) * body.reach;
    (action, weight)
}

/// From 0 to 1, slow at both ends.
fn ease(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

#[cfg(test)]
mod tests;
