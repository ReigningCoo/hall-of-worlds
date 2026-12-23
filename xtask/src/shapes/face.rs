//! Measuring a person's head all round (`shared::body::PERSON_FACE`): how far its skin
//! is from the middle of the head in each of the shared body's directions, in shares of
//! the head's half width, half height and half depth. The eyes, which MakeHuman keeps
//! apart from the skin, are measured with it, or their sockets would be holes.

use std::fmt::Write;

use shared::body::{FACE_LOWEST, FACE_RISES, FACE_TURNS, PERSON_FACE};

use super::cut::{dot, minus};
use super::mesh::{Mesh, Point};

/// The middle of the head, and half its width, height and depth, in the mesh's own
/// units: chosen so the skull fills the rounded head of our frames, without its ears.
const MIDDLE: Point = [0.0, 7.325, 0.57];
const HALF: Point = [0.747, 1.165, 0.96];
/// Nothing below the shoulders is looked at.
const SHOULDERS: f64 = 5.6;
/// Between these turns the ears and shoulders are in the way below the eyes, so what is
/// there is taken from either side of them.
const EARS: (usize, usize) = (7, 10);
/// The lowest rise the ears are still in the way at.
const EYES: i32 = 1;

pub type Face = [[i32; FACE_TURNS.len()]; FACE_RISES.len()];

pub fn measure(mesh: &Mesh) -> Face {
    let faces: Vec<[Point; 3]> = (mesh.skin.iter().chain(&mesh.eye))
        .filter(|face| (face.iter()).all(|&at| mesh.points[at][1] > SHOULDERS))
        .flat_map(|face| {
            let at = |corner: usize| {
                let from = minus(mesh.points[face[corner]], MIDDLE);
                [0, 1, 2].map(|way| from[way] / HALF[way])
            };
            (1..face.len() - 1).map(move |next| [at(0), at(next), at(next + 1)])
        })
        .collect();
    let mut measured = PERSON_FACE;
    for (row, rise) in measured.iter_mut().zip(FACE_RISES) {
        for (column, far) in row.iter_mut().enumerate() {
            let way = way(rise, column);
            let found = faces.iter().filter_map(|face| reach(face, way));
            let found = found.fold(0.0, f64::max);
            // Ears stand out of the head's width.
            let most = if way[0] > 0.0 { 1.0 / way[0] } else { f64::MAX };
            *far = (found.min(most) * 1000.0).round() as i32;
        }
        if rise <= EYES {
            let (from, to) = EARS;
            let (near, past) = (f64::from(row[from]), f64::from(row[to]));
            let turned = |at: usize| f64::from(FACE_TURNS[at] - FACE_TURNS[from]);
            for (at, far) in row.iter_mut().enumerate().take(to).skip(from + 1) {
                *far = (near + (past - near) * turned(at) / turned(to)).round() as i32;
            }
        }
    }
    measured
}

/// The direction of a row at a column. Straight ahead is a hair to the left, so it
/// never runs along the seam between the mesh's halves.
fn way(rise: i32, column: usize) -> Point {
    let share = f64::from(FACE_LOWEST[column]) / -f64::from(FACE_RISES[FACE_RISES.len() - 1]);
    let rise = f64::from(rise) * if rise < 0 { share } else { 1.0 };
    let turn = f64::from(FACE_TURNS[column]).max(0.05);
    let ((up, level), (across, ahead)) = (rise.to_radians().sin_cos(), turn.to_radians().sin_cos());
    [level * across, up, level * ahead]
}

/// How far along a direction from the middle a face is, if it is crossed at all.
fn reach([a, b, c]: &[Point; 3], way: Point) -> Option<f64> {
    /// Edges count as part of both faces that share them.
    const EDGE: f64 = 1e-4;
    let (ab, ac) = (minus(*b, *a), minus(*c, *a));
    let square = cross(way, ac);
    let size = dot(ab, square);
    if size.abs() < 1e-12 {
        return None;
    }
    let from = a.map(|value| -value);
    let u = dot(from, square) / size;
    let turned = cross(from, ab);
    let v = dot(way, turned) / size;
    let far = dot(ac, turned) / size;
    (u >= -EDGE && v >= -EDGE && u + v <= 1.0 + EDGE && far > 0.0).then_some(far)
}

fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The table, as `shared::body::measured_face` keeps it.
pub fn table(face: &Face) -> String {
    let mut text = String::from("Person's face: thousandths of the head's half sizes\n");
    for row in face {
        let row: Vec<String> = row.iter().map(i32::to_string).collect();
        // Writing into a `String` can't fail, so the result is left unused.
        let _ = writeln!(text, "    [{}],", row.join(", "));
    }
    text
}
