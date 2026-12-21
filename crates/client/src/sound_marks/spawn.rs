//! A marker standing on the ground where each heard sound was made, while
//! Sound Markers allows it, taken away once faded.

use bevy::prelude::*;
use shared::spot::CELL_SPAN;

use super::look::{LIFE, arcs, strength};
use super::material::MarkMaterial;
use crate::common::{DrawnGround, HallBend, Preferences, Sneaking, SoundHeard};
use crate::dungeon_map::CELL_SIZE;

/// How wide a marker is, in cells.
const ACROSS: f32 = 0.5;
/// The most markers showing at once; the oldest go first.
const MOST: usize = 32;

/// A marker showing: when heard (`Time`'s seconds), how strongly it shows,
/// and its pin at the screen's edge, once it has one.
#[derive(Component)]
pub(super) struct Mark {
    pub born: f32,
    pub strength: f32,
    pub pin: Option<Entity>,
}

/// The one quad every marker lies on, made on first use.
#[derive(Resource, Default)]
pub(super) struct MarkQuad(Option<Handle<Mesh>>);

/// A marker for each sound heard this frame, if markers show now.
pub(super) fn take_heard(
    mut heard: MessageReader<SoundHeard>,
    (preferences, sneaking, time): (Res<Preferences>, Res<Sneaking>, Res<Time>),
    (ground, bend): (Res<DrawnGround>, Res<HallBend>),
    marks: Query<(Entity, &Mark)>,
    (mut quad, mut meshes): (ResMut<MarkQuad>, ResMut<Assets<Mesh>>),
    mut materials: ResMut<Assets<MarkMaterial>>,
    mut commands: Commands,
) {
    if !preferences.audio.markers.shown(sneaking.0) {
        heard.clear();
        return;
    }
    let mut showing: Vec<(f32, Entity, Option<Entity>)> =
        marks.iter().map(|(e, m)| (m.born, e, m.pin)).collect();
    for sound in heard.read() {
        if showing.len() >= MOST {
            showing.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (_, oldest, pin) = showing.remove(0);
            commands.entity(oldest).despawn();
            if let Some(pin) = pin {
                commands.entity(pin).despawn();
            }
        }
        let still = preferences.graphics.reduce_motion;
        let shows = strength(sound.share);
        let born = time.elapsed_secs_wrapped();
        let material = MarkMaterial::new(shows, born, arcs(sound.share), still);
        let mesh = (quad.0)
            .get_or_insert_with(|| {
                meshes.add(Rectangle::new(ACROSS * CELL_SIZE, ACROSS * CELL_SIZE))
            })
            .clone();
        let place = standing_at(sound.at, &ground, &bend);
        let mark = Mark {
            born: time.elapsed_secs(),
            strength: shows,
            pin: None,
        };
        let entity = (commands.spawn((
            mark,
            Mesh3d(mesh),
            MeshMaterial3d(materials.add(material)),
            place,
        )))
        .id();
        showing.push((time.elapsed_secs(), entity, None));
    }
}

/// Where a marker stands: on the ground at `at` (cells), on the bent Hall's
/// floor there; the shader turns it to face the camera.
fn standing_at(at: Vec3, ground: &DrawnGround, bend: &HallBend) -> Transform {
    let span = CELL_SPAN as f32;
    let units = ((at.x * span).round() as i64, (at.y * span).round() as i64);
    let drawn = ground.origin.units(units);
    let height = ground.height_at(drawn.x, drawn.y);
    let straight = Vec3::new(drawn.x, height, drawn.y) * CELL_SIZE;
    Transform::from_translation(bend.shift(straight, CELL_SIZE))
}

/// Markers (and their pins) faded out go; all go off the level view.
pub(super) fn expire_marks(time: Res<Time>, marks: Query<(Entity, &Mark)>, mut commands: Commands) {
    let now = time.elapsed_secs();
    for (entity, mark) in &marks {
        if now - mark.born > LIFE {
            commands.entity(entity).despawn();
            if let Some(pin) = mark.pin {
                commands.entity(pin).despawn();
            }
        }
    }
}

/// Leaving the level view: every marker goes.
pub(super) fn clear_marks(marks: Query<(Entity, &Mark)>, mut commands: Commands) {
    for (entity, mark) in &marks {
        commands.entity(entity).despawn();
        if let Some(pin) = mark.pin {
            commands.entity(pin).despawn();
        }
    }
}
