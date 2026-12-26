//! Drawing one step of a body changing into another: the blended body, turned between
//! the two bodies' turns and drawn between their sizes, so the first and last steps
//! fill the token as the bodies themselves do.

use bevy::prelude::*;
use shared::body::{BLEND_WHOLE, Hair, Layout};

use super::super::colours::{FLESH, PAINTED, material};
use super::super::hand::Ends;
use super::super::morph::{MorphLook, blend_colours};
use super::super::{CAMERA_AT, CAMERA_UP, Part, VIEW_WIDTH};
use super::{
    Colours, Cover, MARGIN_PIXELS, PIXELS_PER_CELL, Shaped, TILT, build_coated, coat_hair, details,
    flesh, hair, marks, plumage, shaded, skin, turn_of, underwear,
};

/// A token's picture is two cells square.
const CELLS: f32 = 2.0;

pub(in crate::item_art) fn morph_parts(
    look: &MorphLook,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let camera = Transform::from_translation(CAMERA_AT).looking_at(Vec3::ZERO, CAMERA_UP);
    placed(look)
        .into_iter()
        .map(|(shaped, colour)| Part {
            mesh: meshes.add(shaped.mesh()),
            material: materials.add(material(colour)),
            transform: Transform::from_rotation(camera.rotation),
        })
        .collect()
}

/// The blended body's pieces in their colours, turned as seen and placed in the
/// picture.
pub(in crate::item_art) fn placed(look: &MorphLook) -> Vec<(Shaped, [u8; 3])> {
    let t = look.along();
    let share = t as f32 / BLEND_WHOLE as f32;
    let layout = Layout::blend(&look.from, &look.to, t);
    let colours = blend_colours(&look.colours[0], &look.colours[1], t);
    let hair = look.hair[usize::from(t >= BLEND_WHOLE / 2)];
    // Their sizes are the same without markings, and quicker told.
    let bare = |end: usize| Colours {
        marks: None,
        ..look.colours[end]
    };
    // As big in the picture as the bodies at either end, never overflowing it.
    let (from_turn, to_turn) = (turn_of(&look.from), turn_of(&look.to));
    let from = filling(&pieces(&look.from, look.hair[0], &bare(0)), from_turn).0;
    let to = filling(&pieces(&look.to, look.hair[1], &bare(1)), to_turn).0;
    let turn = from_turn + (to_turn - from_turn) * share;
    let pieces = pieces(&layout, hair, &colours);
    let (fits, middle) = filling(&pieces, turn);
    let scale = (from + (to - from) * share).min(fits);
    let view = view(turn);
    let [skin, marked, coat, feathers, hair, mane, flesh, details] = pieces;
    [
        (skin, colours.skin),
        (
            marked,
            colours.marks.map_or(colours.skin, |marks| marks.colour),
        ),
        (coat, colours.coat),
        (feathers, colours.feathers),
        (hair, colours.hair),
        (mane, colours.mane),
        (flesh, FLESH),
        (details, PAINTED),
    ]
    .into_iter()
    .filter(|(shaped, _)| !shaped.is_empty())
    .map(|(shaped, colour)| (shaped.placed(view, |seen| (seen - middle) * scale), colour))
    .collect()
}

fn view(turn: f32) -> Quat {
    Quat::from_rotation_x(TILT) * Quat::from_rotation_y(turn)
}

/// The skin, its markings, a taur's coat, feathers, hair, an animal's long hair,
/// bare red skin and an animal's details, in colours of their own.
/// Hair goes on the larger head: a taur's upper body's, unless it is still growing out
/// of a body whose own head is shrinking away.
pub(in crate::item_art) fn pieces(layout: &Layout, styled: Hair, colours: &Colours) -> [Shaped; 8] {
    let ((skin, coat), feathers) = (build_coated(layout), plumage(layout, colours));
    let drawn = skin.triangles.clone();
    let upper = layout.upper_body();
    let own = upper.as_ref().unwrap_or(layout);
    let (skin, underwear) = match skin::is_person(own) {
        true => underwear::split(own, skin, colours.top()),
        false => (skin, Shaped::default()),
    };
    let (skin, marked) = marks::split(layout, skin, colours.marks);
    let head = match upper {
        Some(upper) if upper.head.length >= layout.head.length => upper,
        _ => *layout,
    };
    let skin = shaded(own, skin);
    let hair = hair(&head, styled, Cover::default());
    let mut details = details(layout, colours, &drawn, &Ends::default());
    details.add_painted(underwear, underwear::colour_on(colours.skin));
    [
        skin,
        marked,
        coat,
        feathers,
        hair,
        coat_hair(layout),
        flesh(layout).into(),
        details,
    ]
}

/// How much to scale these, seen at this turn, to fill a token's picture with room for
/// its black edge, and their middle as seen.
fn filling(pieces: &[Shaped; 8], turn: f32) -> (f32, Vec3) {
    let view = view(turn);
    let (mut low, mut high) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    for corner in pieces.iter().flat_map(Shaped::corners) {
        let seen = view * *corner;
        low = low.min(seen);
        high = high.max(seen);
    }
    let world_per_pixel = VIEW_WIDTH / (CELLS * PIXELS_PER_CELL);
    let room = (CELLS * PIXELS_PER_CELL - 2.0 * MARGIN_PIXELS) * world_per_pixel;
    let size = (high - low).max(Vec3::splat(1.0));
    (room / size.x.max(size.y), (low + high) / 2.0)
}
