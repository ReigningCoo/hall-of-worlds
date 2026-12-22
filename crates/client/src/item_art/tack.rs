//! Tack's pictures (companions' home plan PR 9, `shared::tack`): the same pieces a
//! beast's model wears (`body::tack_on`), as they lie on a horse or a donkey, without
//! the beast: a collar with its pouch, panniers with their pad and baskets, a saddle
//! with its girth and saddlebags.

use bevy::prelude::*;
use shared::body::Layout;
use shared::creature::CreatureKind;
use shared::tack::{Tack, TackForm};

use super::body::{Shaped, tack_on};
use super::colours::material;
use super::{CAMERA_AT, CAMERA_UP, Part, VIEW_WIDTH};

/// How much of the picture's width and height it may fill.
const FILL: f32 = 0.92;

/// Whose it is drawn as, and how it is seen: turned from facing whoever looks, and from
/// this far above.
fn posed(tack: Tack) -> (CreatureKind, Quat) {
    let seen = |turn: f32, above: f32| Quat::from_rotation_x(above) * Quat::from_rotation_y(turn);
    match tack {
        Tack::Collar => (CreatureKind::Horse, seen(0.6, 0.75)),
        Tack::Belt => (CreatureKind::Donkey, seen(0.4, 0.6)),
        Tack::Saddle => (CreatureKind::Horse, seen(0.95, 0.5)),
    }
}

/// Its parts (`Look::Tack`), against the picture's `VIEW_WIDTH` of 2.5.
pub(super) fn tack_parts(
    form: &TackForm,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let (beast, view) = posed(form.tack);
    let Some(layout) = Layout::of(beast) else {
        return Vec::new();
    };
    let parts = tack_on(&layout, form).0;
    let corners = || parts.iter().flat_map(|part| part.2.iter().flatten());
    let (low, high) = corners().fold((Vec3::MAX, Vec3::MIN), |(low, high), corner| {
        let seen = view * *corner;
        (low.min(seen), high.max(seen))
    });
    let shape = form.tack.kind().def().shape;
    let (wide, tall) = (shape.width as f32, shape.height as f32);
    let room = Vec2::new(wide, tall) * VIEW_WIDTH / wide.max(tall) * FILL;
    let scale = (room / (high - low).truncate()).min_element();
    let middle = (low + high) / 2.0;
    // The picture's plane faces the camera, as weapons' do.
    let camera = Transform::from_translation(CAMERA_AT).looking_at(Vec3::ZERO, CAMERA_UP);
    parts
        .into_iter()
        .map(|(stuff, _, triangles)| Part {
            mesh: meshes.add(
                Shaped::from(triangles)
                    .placed(view, |seen| (seen - middle) * scale)
                    .mesh(),
            ),
            // Its straps are seen from inside too, with nobody in them.
            material: materials.add(StandardMaterial {
                double_sided: true,
                cull_mode: None,
                ..material(stuff.colour(form))
            }),
            transform: Transform::from_rotation(camera.rotation),
        })
        .collect()
}
