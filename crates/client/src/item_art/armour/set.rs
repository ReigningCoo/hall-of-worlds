//! An armour set's model: each of its pieces built in place on one body frame, as its
//! own location builds it, each coloured as that location colours it.

use bevy::prelude::*;
use shared::armour::set::SetForm;
use shared::body::Frame;
use shared::creature::CreatureKind;
use shared::item::Quality;

use super::{Cover, Model, arms, feet, hands, head, legs, neck, shoulders, torso, waist};
use crate::item_art::body::{Shaped, Triangle};
use crate::item_art::hand::Grips;
use crate::item_art::{CAMERA_AT, CAMERA_UP, OUTLINE_PIXELS, Part, SetLook, VIEW_WIDTH};

/// How many of a picture's pixels are one cell, for the margin's sake.
const PIXELS_PER_CELL: f32 = 64.0;
/// Pixels kept clear round it, for its black edge.
const MARGIN_PIXELS: f32 = OUTLINE_PIXELS + 2.0;
/// Seen as the bare body is: turned a little to its right and from a little above.
const TURN: f32 = 0.35;
const TILT: f32 = 0.25;

/// Triangles with what they are made of.
pub(in crate::item_art) type Coloured = Vec<(Vec<Triangle>, StandardMaterial)>;

/// The same, each with what it covers.
pub(in crate::item_art) type Covered = Vec<(Vec<Triangle>, StandardMaterial, Cover)>;

/// Every piece of a set built on this frame, as worn, each part with its material.
/// `digits` is how many digits each hand has, and `grips` how they are held, for its
/// gauntlets.
pub(in crate::item_art) fn build(
    form: &SetForm,
    frame: &Frame,
    (digits, grips): (u8, Grips),
    quality: Option<Quality>,
) -> Covered {
    let mut all = Covered::new();
    let mut add = |model: Model, colour: &dyn Fn(super::Stuff) -> StandardMaterial| {
        for (stuff, triangles, cover) in model.covered() {
            all.push((triangles, colour(stuff), cover));
        }
    };
    let torso = &form.torso;
    add(torso::build(torso, frame), &|s| {
        torso::material_of(s, torso, quality)
    });
    if let Some(piece) = &form.waist {
        add(waist::build(piece, frame), &|s| {
            waist::material_of(s, piece, quality)
        });
    }
    if let Some(piece) = &form.legs {
        add(legs::build(piece, frame), &|s| {
            legs::material_of(s, piece, quality)
        });
    }
    if let Some(piece) = &form.feet {
        add(feet::build(piece, frame), &|s| {
            feet::material_of(s, piece, quality)
        });
    }
    if let Some(piece) = &form.arms {
        add(arms::build(piece, frame), &|s| {
            arms::material_of(s, piece, quality)
        });
    }
    if let Some(piece) = &form.hands {
        let model = hands::build_pair(piece, frame, digits, grips);
        add(model, &|s| hands::material_of(s, piece, quality));
    }
    if let Some(piece) = &form.shoulders {
        let model = shoulders::build_pair(piece, frame);
        add(model, &|s| shoulders::material_of(s, piece, quality));
    }
    if let Some(piece) = &form.head {
        add(head::build(piece, frame), &|s| {
            head::material_of(s, piece, quality)
        });
    }
    if let Some(piece) = &form.neck {
        // An aventail hangs from the set's own helmet.
        let model = match &form.head {
            Some(helmet) => neck::build_under(piece, frame, &helmet.rim(frame)),
            None => neck::build(piece, frame),
        };
        add(model, &|s| neck::material_of(s, piece, quality));
    }
    all
}

/// A set as worn on an ordinary body, turned and fitted to its cells, filling its
/// picture.
pub(in crate::item_art) fn set_parts(
    look: &SetLook,
    quality: Option<Quality>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let frame = Frame::of(CreatureKind::Human).expect("people have a frame");
    let pieces = (build(&look.form, &frame, (look.digits, Grips::FLAT), quality).into_iter())
        .map(|(triangles, material, _)| (triangles, material))
        .collect();
    fit(pieces, look.cells, TURN, meshes, materials)
}

/// Parts built on a frame, turned as a body is seen and fitted to these cells.
pub(in crate::item_art) fn fit(
    pieces: Coloured,
    cells: (u8, u8),
    turned: f32,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let pieces = (pieces.into_iter())
        .map(|(triangles, material)| (triangles.into(), material))
        .collect();
    fit_standing(pieces, cells, turned, None, meshes, materials)
}

/// As `fit`, or with `scale` (the share of the picture's height a millimetre
/// takes), drawn at that scale standing on the picture's floor instead, unless
/// it would overflow: every character to the same scale.
pub(in crate::item_art) fn fit_standing(
    pieces: Vec<(Shaped, StandardMaterial)>,
    cells: (u8, u8),
    turned: f32,
    scale: Option<f32>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let view = Quat::from_rotation_x(TILT) * Quat::from_rotation_y(turned);
    let pieces: Vec<(Shaped, StandardMaterial)> = (pieces.into_iter())
        .map(|(shaped, material)| (shaped.placed(view, |point| point), material))
        .collect();
    let corners = pieces.iter().flat_map(|(shaped, _)| shaped.corners());
    let (low, high) = corners.fold(
        (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
        |(low, high), &corner| (low.min(corner), high.max(corner)),
    );
    let (wide, long) = (cells.0 as f32, cells.1 as f32);
    let world_per_pixel = VIEW_WIDTH / (wide.max(long) * PIXELS_PER_CELL);
    let room = |cells: f32| (cells * PIXELS_PER_CELL - 2.0 * MARGIN_PIXELS) * world_per_pixel;
    let size = high - low;
    let filling = (room(long) / size.y).min(room(wide) / size.x);
    let mut middle = (low + high) / 2.0;
    let scale = match scale {
        Some(share) => {
            let scale = (share * room(long)).min(filling);
            // Feet on the floor: the middle moved up so the lowest point is there.
            middle.y = low.y + room(long) / scale / 2.0;
            scale
        }
        None => filling,
    };
    let camera = Transform::from_translation(CAMERA_AT).looking_at(Vec3::ZERO, CAMERA_UP);
    pieces
        .into_iter()
        .filter(|(shaped, _)| !shaped.is_empty())
        .map(|(shaped, material)| {
            let shaped = shaped.placed(Quat::IDENTITY, |point| (point - middle) * scale);
            Part {
                mesh: meshes.add(shaped.mesh()),
                material: materials.add(material),
                transform: Transform::from_rotation(camera.rotation),
            }
        })
        .collect()
}
