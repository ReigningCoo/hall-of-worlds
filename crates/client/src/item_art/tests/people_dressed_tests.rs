//! No skin comes out through what people wear, standing, walking or sitting.

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use shared::body::{Frame, Hair, Joint, Layout, Side};
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::sheet::Appearance;
use shared::wear::WornLook;

use crate::animation::Moment;

use super::people_sheets::{heads, is_people, look_as, look_of, sets, with_hair};
use super::sheets::drawn;
use super::sheets::model::{Face, built};
use super::side_by_side::side_by_side;
use crate::item_art::Look;
use crate::item_art::body::{by_the_tail, underwear};
use crate::item_art::colours::Colours;

/// How far behind the skin what it came out of is looked for, and how far in front what
/// still covers it, in millimetres.
const BEHIND: f32 = 25.0;
const BEFORE: f32 = 90.0;
/// How much of the skin may be: what shows beside a strap, a neckline or the seam of a
/// sleeve is counted too. Before peoples had one skin, up to 0.19 was, of the taurs' and
/// giants' in underclothes.
const MOST: f32 = 0.04;

/// Triangles by the cubes of space they are in.
struct Worn<'a> {
    faces: Vec<&'a Face>,
    cubes: HashMap<IVec3, Vec<usize>>,
}

const CUBE: f32 = 60.0;

impl<'a> Worn<'a> {
    fn new(faces: Vec<&'a Face>) -> Self {
        let mut cubes: HashMap<IVec3, Vec<usize>> = HashMap::new();
        for (at, face) in faces.iter().enumerate() {
            let [a, b, c] = face.corners;
            let low = (a.min(b).min(c) / CUBE).floor().as_ivec3();
            let high = (a.max(b).max(c) / CUBE).floor().as_ivec3();
            for x in low.x..=high.x {
                for y in low.y..=high.y {
                    for z in low.z..=high.z {
                        cubes.entry(IVec3::new(x, y, z)).or_default().push(at);
                    }
                }
            }
        }
        Worn { faces, cubes }
    }

    /// Whether anything worn is this way from a point, no further than `far`.
    fn is_there(&self, from: Vec3, way: Vec3, far: f32) -> bool {
        let steps = (far / (CUBE * 0.25)).ceil() as i32;
        let cubes: HashSet<IVec3> = (0..=steps)
            .map(|step| from + way * (far * step as f32 / steps as f32))
            .map(|at| (at / CUBE).floor().as_ivec3())
            .collect();
        (cubes
            .iter()
            .filter_map(|cube| self.cubes.get(cube))
            .flatten())
        .any(|&at| hit(&self.faces[at].corners, from, way).is_some_and(|off| off <= far))
    }
}

/// How far along a way from a point it meets a triangle.
fn hit([a, b, c]: &[Vec3; 3], from: Vec3, way: Vec3) -> Option<f32> {
    let (ab, ac) = (*b - *a, *c - *a);
    let across = way.cross(ac);
    let turn = ab.dot(across);
    if turn.abs() < 1e-6 {
        return None;
    }
    let to = from - *a;
    let u = to.dot(across) / turn;
    let round = to.cross(ab);
    let v = way.dot(round) / turn;
    let off = ac.dot(round) / turn;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && off > 0.05).then_some(off)
}

/// The share of a people's skin from its neck to its ankles and wrists that has come
/// out through what it wears, with one of the places.
fn out(kind: CreatureKind, sex: Gender, worn: &[WornLook], moment: Moment) -> (f32, Option<Vec3>) {
    out_of(kind, &look_as(kind, sex, worn), moment, false)
}

/// The same of a look, or of the head above the neck.
fn out_of(kind: CreatureKind, look: &Look, moment: Moment, head: bool) -> (f32, Option<Vec3>) {
    let built = built(look);
    let standing = built.faces(Moment::Rest);
    let mut faces = built.faces(moment);
    let layout = Layout::of(kind).expect("a body");
    let (frame, offset) = layout.worn_frame().expect("a frame");
    // Models stand at their kind's own height, frames at a person's.
    let size = frame.height as f32 / Frame::usual_height(kind) as f32;
    for corner in faces.iter_mut().flat_map(|face| &mut face.corners) {
        *corner *= size;
    }
    let ours = |at: Vec3| {
        let at = at * size - IVec3::from(offset).as_vec3();
        if head {
            // Not the ears, which hats leave out; what hides them is tested apart.
            return at.y > frame.chin as f32 && at.x.abs() < frame.head.0 as f32 * 1.02;
        }
        let wrist = frame.joint(Joint::Wrist(Side::Left));
        let hand = at.x.abs() > wrist[0] as f32 - 60.0 && at.y < wrist[1] as f32 + 40.0;
        !hand && at.y > frame.ankle as f32 + 50.0 && at.y < frame.neck_base as f32
    };
    // The skin is a model's first piece; underwear is painted on it.
    let [r, g, b] = underwear::colour_on(Colours::of(kind, &Appearance::default()).skin);
    let bare = [
        faces[0].colour,
        Color::srgb_u8(r, g, b).to_linear().to_vec3(),
    ];
    let worn = Worn::new(
        faces
            .iter()
            .filter(|face| !bare.contains(&face.colour))
            .collect(),
    );
    let mut seen = HashSet::new();
    let (mut all, mut out, mut place) = (0, 0, None);
    for (face, standing) in faces.iter().zip(&standing) {
        if !bare.contains(&face.colour) {
            continue;
        }
        for (corner, at) in face.corners.into_iter().enumerate() {
            let new = seen.insert(at.to_array().map(f32::to_bits));
            let at_rest = standing.corners[corner];
            if !new || !ours(at_rest) || by_the_tail(&layout, at_rest * size) {
                continue;
            }
            all += 1;
            let way = face.normals[corner].normalize_or(Vec3::Y);
            if worn.is_there(at, -way, BEHIND) && !worn.is_there(at, way, BEFORE) {
                out += 1;
                place = Some(standing.corners[corner] * size);
            }
        }
    }
    (out as f32 / all as f32, place)
}

fn check(names: &[&str]) {
    let mut sets = sets::all();
    sets.retain(|(name, _)| names.contains(&name.as_str()));
    assert_eq!(sets.len(), names.len());
    let peoples = drawn().filter(|kind| is_people(*kind));
    let cases: Vec<_> = peoples
        .flat_map(|kind| sets.iter().map(move |set| (kind, set)))
        .collect();
    let wrong = side_by_side(&cases, |&(kind, (set, worn))| {
        let mut wrong = Vec::new();
        // The same clothes on both, a woman's body no further out in any.
        let looks = [
            (Gender::Male, Moment::Standing),
            (Gender::Male, Moment::Walking(0.2)),
            (Gender::Male, Moment::Sitting),
            (Gender::Male, Moment::Reaching(1.55)),
            (Gender::Female, Moment::Reaching(1.55)),
            (Gender::Female, Moment::Standing),
        ];
        for (sex, moment) in looks {
            let (share, place) = out(kind, sex, worn, moment);
            if share > MOST {
                wrong.push(format!(
                    "{kind:?} {sex:?} {set} {moment:?}: {share:.3} {place:?}"
                ));
            }
        }
        wrong
    })
    .concat();
    assert!(wrong.is_empty(), "skin shows:\n{}", wrong.join("\n"));
}

// Apart, so they run at the same time.
#[test]
fn no_skin_shows_through_clothes() {
    check(&["Underclothes", "Light clothes", "Doublet"]);
}

#[test]
fn no_skin_shows_through_skirts() {
    check(&["Skirt", "Robe"]);
}

#[test]
fn no_skin_shows_through_armour() {
    check(&["Mail", "Plate"]);
}

/// Every way of wearing hair and a beard, and everything worn on a head or round a
/// neck: no face comes out through any of it.
fn check_heads(kinds: &[CreatureKind]) {
    /// Hair grows out of the skin at its edges.
    const MOST: f32 = 0.03;
    let mut wrong = Vec::new();
    for &kind in kinds {
        // The hollow behind an ear counts too, the same on a bare head.
        let bald = with_hair(look_of(kind, &[]), Some(Hair::NONE));
        let (bare, _) = out_of(kind, &bald, Moment::Standing, true);
        for (name, hair, worn) in heads::hair().into_iter().chain(heads::worn_on_heads()) {
            let look = with_hair(look_of(kind, &worn), hair);
            let (share, place) = out_of(kind, &look, Moment::Standing, true);
            if share - bare > MOST {
                wrong.push(format!("{kind:?} {name}: {share:.3} {place:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "a face shows:\n{}", wrong.join("\n"));
}

#[test]
fn no_face_shows_through_what_is_on_a_head() {
    check_heads(&[CreatureKind::Human]);
}

#[test]
fn no_face_shows_through_what_is_on_a_goblins_head() {
    check_heads(&[CreatureKind::Goblin]);
}

#[test]
fn no_face_shows_through_what_is_on_a_dwarfs_head() {
    check_heads(&[CreatureKind::Dwarf]);
}

#[test]
fn no_face_shows_through_what_is_on_an_orcs_head() {
    check_heads(&[CreatureKind::Orc]);
}

#[test]
fn no_face_shows_through_what_is_on_a_giants_head() {
    check_heads(&[CreatureKind::Giant]);
}
