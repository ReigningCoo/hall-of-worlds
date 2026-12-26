//! A plain body to dress, built from its frame in millimetres: everything worn is made in
//! place on the same frame, so it is drawn on this. Smooth shapes, a little turned and
//! seen slightly from above, as a token shows a character.

use bevy::prelude::*;
use shared::body::{Hair, Layout, Limb, Role};

use super::colours::{Colours, FLESH, PAINTED, material};
use super::hand::Ends;
use super::{CAMERA_AT, CAMERA_UP, OUTLINE_PIXELS, Part, VIEW_WIDTH};

mod animal;
mod antlers;
mod arms;
pub(super) mod arthropods;
mod birds;
mod coat_hair;
mod coat_shape;
mod curve;
mod details;
mod dragons;
mod extras;
mod features;
mod fishes;
mod fit;
mod flesh;
mod fringe;
mod hair;
mod head;
mod hide;
mod horns;
mod humps;
mod jelly;
mod laid;
mod legs;
mod marks;
mod morph;
mod mouth;
mod neck_and_head;
mod neck_curve;
mod orb;
mod ovals;
mod person;
mod plumage;
mod reptiles;
mod ruff;
mod shank;
mod shaped;
mod shapes;
mod skin;
mod smooth;
mod snakes;
mod tack;
mod tail;
mod trunk;
mod wings;

pub(super) use birds::Kind;
pub(super) use coat_hair::coat_hair;
pub(super) use details::details;
pub(super) use fishes::is_fish;
use fit::fitted;
pub(super) use fit::turn_of;
pub(super) use flesh::flesh;
pub(super) use hair::{Cover, ears_hidden, hair};
pub(super) use head::{HeadAxes, crown};
pub(super) use hide::shaded;
pub(super) use horns::horns_of;
pub(super) use marks::split as split_marks;
#[cfg(test)]
pub(super) use morph::placed as morph_placed;
pub(super) use morph::{morph_parts, pieces as bare_pieces};
use neck_and_head::neck_and_head;
pub(super) use person::underwear;
pub(super) use plumage::{plumage, wing_joints};
pub(super) use shaped::{Shaped, WingShare, mesh_of, mesh_with};
pub(super) use shapes::{blob, limb, loft, tube};
#[cfg(test)]
pub(super) use skin::by_the_tail;
pub(super) use skin::is_wyrm;
pub(super) use skin::{Skin, is_person};
pub(super) use smooth::smooth_all;
pub(super) use snakes::is_snake;
pub(super) use tack::{Hold, tack_on};
pub(super) use tail::tail_path;
#[cfg(test)]
pub(super) use trunk::Girth;
pub(super) use trunk::{neck_root, trunk_depth, trunk_half};

/// What an upright body's picture takes up, wide and long: only the proportions
/// matter. An animal's is square, as its token is.
pub(super) const CELLS: (u8, u8) = (1, 2);
const BEAST_CELLS: (u8, u8) = (2, 2);

/// What a body's picture takes up.
pub(super) fn cells(layout: &Layout) -> (u8, u8) {
    layout.frame().map_or(BEAST_CELLS, |_| CELLS)
}
/// How many of a picture's pixels are one cell, for the margin's sake.
const PIXELS_PER_CELL: f32 = 64.0;
/// Pixels kept clear round it, for its black edge.
const MARGIN_PIXELS: f32 = OUTLINE_PIXELS + 2.0;
/// Turned a little to its right, so its sides show.
const TURN: f32 = 0.35;
/// Seen a little from above, about as a token is.
const TILT: f32 = 0.25;
/// Points round anything round, and rings along a head.
pub(super) const ROUND: usize = 12;
const HEAD_RINGS: usize = 8;

pub(super) type Triangle = [Vec3; 3];

fn point(mm: [i32; 3]) -> Vec3 {
    Vec3::new(mm[0] as f32, mm[1] as f32, mm[2] as f32)
}

/// The body, in millimetres, standing as its layout says, with whatever it has beyond
/// a person's: an animal's, a people's and a bird's smooth (`animal.rs`, `person.rs`,
/// `birds.rs`, and so on), any other faceted.
pub(super) fn build(layout: &Layout) -> Shaped {
    if skin::is_animal(layout) {
        return animal::build(layout);
    }
    if skin::is_person(layout) {
        return person::build(layout);
    }
    if skin::is_bird(layout) {
        return birds::build(layout);
    }
    if skin::is_bat(layout) {
        return birds::bat::build(layout);
    }
    if skin::is_reptile(layout) {
        return reptiles::build(layout);
    }
    if snakes::is_snake(layout) {
        return snakes::build(layout);
    }
    if fishes::is_fish(layout) {
        return fishes::build(layout);
    }
    if jelly::is_jelly(layout) {
        return jelly::build(layout);
    }
    if orb::is_orb(layout) {
        return orb::build(layout);
    }
    if arthropods::is_arthropod(layout) {
        return arthropods::build(layout);
    }
    let mut triangles = Vec::new();
    trunk_and_coat(&mut triangles, layout);
    neck_and_head(&mut triangles, layout);
    limbs(&mut triangles, layout);
    features::rear(&mut triangles, layout);
    triangles.into()
}

/// The same with the arms' skin apart, as a dressed body bends them apart (the
/// rest never with the forearms or hands, as what is worn over it): the rest,
/// the arms, and a people's underwear, with a top or not.
fn build_apart(layout: &Layout, top: bool, ends: Ends) -> [Shaped; 3] {
    if skin::is_person(layout) {
        return person::build_apart(layout, top, ends);
    }
    let (mut rest, mut arms) = (Vec::new(), Vec::new());
    trunk_and_coat(&mut rest, layout);
    neck_and_head(&mut rest, layout);
    limbs_of(&mut rest, layout, |role| !is_arm(role));
    features::rear(&mut rest, layout);
    limbs_of(&mut arms, layout, is_arm);
    [rest.into(), arms.into(), Shaped::default()]
}

fn is_arm(role: Role) -> bool {
    matches!(role, Role::Arm | Role::WingArm)
}

/// The trunk, with any fleece round it and humps on its back.
fn trunk_and_coat(triangles: &mut Vec<Triangle>, layout: &Layout) {
    trunk::build(triangles, layout);
    coat_shape::fleece(triangles, layout);
    humps::build(triangles, layout);
}

/// Each limb, by its role.
fn limbs(triangles: &mut Vec<Triangle>, layout: &Layout) {
    limbs_of(triangles, layout, |_| true);
}

/// The limbs of the roles `which` takes.
fn limbs_of(triangles: &mut Vec<Triangle>, layout: &Layout, which: impl Fn(Role) -> bool) {
    for limb in layout.limbs().filter(|limb| which(limb.role)) {
        limb_of(triangles, layout, limb);
    }
}

fn limb_of(triangles: &mut Vec<Triangle>, layout: &Layout, limb: &Limb) {
    match limb.role {
        Role::Arm | Role::WingArm => arms::build(triangles, layout, limb),
        Role::Leg | Role::Foreleg | Role::Hindleg | Role::JointedLeg => {
            legs::build(triangles, layout, limb, layout.parts.feet)
        }
    }
}

/// The body's skin, and apart from it the coat of a taur's lower body, which may be
/// another colour.
pub(super) fn build_coated(layout: &Layout) -> (Shaped, Shaped) {
    let Some(upper) = layout.upper_body() else {
        return (build(layout), Shaped::default());
    };
    (build(&upper), lower_coat(layout))
}

/// As `build_coated`, the arms' skin and the underwear apart (`build_apart`): the rest,
/// the arms, the underwear and the coat.
pub(super) fn build_coated_apart(layout: &Layout, top: bool, ends: Ends) -> [Shaped; 4] {
    let upper = layout.upper_body();
    let [rest, arms, underwear] = build_apart(upper.as_ref().unwrap_or(layout), top, ends);
    let coat = upper.map_or_else(Shaped::default, |_| lower_coat(layout));
    [rest, arms, underwear, coat]
}

/// A taur's lower body: trunk, legs and tail, its neck and head left to the upper
/// body, unless it still has one of its own, as when shapeshifting into or out of a
/// taur.
fn lower_coat(layout: &Layout) -> Shaped {
    let mut whole = Shaped::default();
    whole.add_shaped(skin::taur_join(layout));
    if skin::is_animal(layout) || arthropods::is_arthropod(layout) {
        whole.add_shaped(build(layout));
        return whole;
    }
    let mut coat = Vec::new();
    trunk_and_coat(&mut coat, layout);
    if layout.head.length > 0 {
        neck_and_head(&mut coat, layout);
    }
    limbs(&mut coat, layout);
    features::rear(&mut coat, layout);
    whole.add_hard(coat);
    whole
}

/// The colour of an animal's body, or of a taur's lower one.
fn coat_colour(layout: &Layout, colours: &Colours) -> [u8; 3] {
    match layout.upper {
        Some(_) => colours.coat,
        None => colours.skin,
    }
}

/// A bare body standing as this layout says, as tall as `height` beside a person, in
/// these colours, with this hair.
pub(super) fn body_parts(
    layout: &Layout,
    height: i32,
    colours: Colours,
    hair: Hair,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    // The picture's plane faces the camera, as weapons' do.
    let camera = Transform::from_translation(CAMERA_AT).looking_at(Vec3::ZERO, CAMERA_UP);
    let [skin, marked, coat, feathers, hair, mane, flesh, details] =
        fitted(layout, height, hair, &colours);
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
    .map(|(shaped, colour)| Part {
        mesh: meshes.add(shaped.mesh()),
        material: materials.add(material(colour)),
        transform: Transform::from_rotation(camera.rotation),
    })
    .collect()
}

/// Whether a point is not under the ground, give or take what an outline is.
#[cfg(test)]
fn on_ground(at: &Vec3) -> bool {
    at.y > -1.0
}

#[cfg(test)]
mod parts_tests;
#[cfg(test)]
mod tests;
