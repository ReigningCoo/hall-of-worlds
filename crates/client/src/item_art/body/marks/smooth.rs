//! An animal's smooth skin split by its markings: a triangle a marking's edge runs
//! through is cut along that edge, found on its sides, so the edge is a clean line. Its
//! neighbour across a side finds the same place on it, so no gap opens between them.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use shared::sheet::Marks;

use super::super::Shaped;
use super::Body;
use super::dots::Dots;
use super::split::{halved, middle_of};

/// How many times a side is halved to find where a marking's edge crosses it.
const CLOSER: usize = 4;

/// A corner of the skin: where it is and which way is out of it there.
#[derive(Clone, Copy)]
struct Corner {
    at: Vec3,
    out: Vec3,
}

/// The skin's triangles in the coat's colour and in the markings', the same surface.
pub(super) fn split(body: &Body, marks: &Marks, skin: Shaped) -> (Shaped, Shaped) {
    // A reptile's, a snake's or a fish's markings are laid out along it, wide enough for its
    // triangles.
    let by_place = body.reptile.is_some() || body.snake.is_some() || body.fish.is_some();
    let (dots, marks) = match by_place {
        true => (Dots::default(), marks),
        false => {
            let plain = Marks {
                spots: false,
                rosettes: false,
                ..*marks
            };
            (Dots::of(body, marks, &skin), &plain.clone())
        }
    };
    let none = Marks {
        stripes: false,
        ..Marks::brindle(marks.colour)
    };
    let mut marking = Marking {
        body,
        marks,
        dots,
        only_dots: *marks == none,
        corners: HashMap::with_capacity(skin.triangles.len()),
        edges: HashMap::new(),
    };
    let mut sides = [Shaped::default(), Shaped::default()];
    let mut add = |corners: [Corner; 3], marked: bool| {
        let on = &mut sides[usize::from(marked)];
        on.triangles.push(corners.map(|corner| corner.at));
        on.normals.push(corners.map(|corner| corner.out));
    };
    for (triangle, normals) in skin.triangles.into_iter().zip(skin.normals) {
        let corners: [Corner; 3] = std::array::from_fn(|at| Corner {
            at: triangle[at],
            out: normals[at],
        });
        let marked = corners.map(|corner| marking.is_on(corner.at));
        if let Some(odd) = odd_one(marked) {
            // From the corner on the other side of the edge than the other two.
            let [a, b, c] = [0, 1, 2].map(|next| corners[(odd + next) % 3]);
            let (ab, ac) = (marking.edge(a, b), marking.edge(a, c));
            add([a, ab, ac], marked[odd]);
            add([ab, b, c], !marked[odd]);
            add([ab, c, ac], !marked[odd]);
        } else if !by_place
            && is_fine(marks)
            && body.marked(marks, middle_of(&triangle)) != marked[0]
        {
            // Something smaller than the triangle is in it.
            for (part, normals) in halved(triangle).into_iter().zip(halved(normals)) {
                let corners = std::array::from_fn(|at| Corner {
                    at: part[at],
                    out: normals[at].normalize_or_zero(),
                });
                add(corners, body.marked(marks, middle_of(&part)));
            }
        } else {
            add(corners, marked[0]);
        }
    }
    sides.into()
}

/// Whether there may be markings smaller than a triangle, or thinner.
fn is_fine(marks: &Marks) -> bool {
    let small = marks.stripes || marks.eel || marks.cross;
    small || marks.lines || marks.patches.is_some()
}

/// Which corner is the only one marked, or the only one not.
fn odd_one([a, b, c]: [bool; 3]) -> Option<usize> {
    match (a == b, b == c) {
        (true, true) => None,
        (true, false) => Some(2),
        (false, true) => Some(0),
        (false, false) => Some(1),
    }
}

/// A corner's place, as something to look it up by. A corner on the middle line is at 0
/// on one side and at −0 on the other, its mirror: both are made 0.
pub(super) type Key = [u32; 3];

pub(super) fn key(at: Vec3) -> Key {
    at.to_array().map(|value| (value + 0.0).to_bits())
}

/// The markings on a body, remembering what was asked of them: each corner is shared by
/// about six triangles, and each side by two.
struct Marking<'a> {
    body: &'a Body<'a>,
    marks: &'a Marks,
    dots: Dots,
    /// Whether there is nothing but those.
    only_dots: bool,
    corners: HashMap<Key, bool>,
    edges: HashMap<[Key; 2], Corner>,
}

impl Marking<'_> {
    fn is_on(&mut self, at: Vec3) -> bool {
        self.dots.has(key(at))
            || !self.only_dots
                && *(self.corners.entry(key(at)))
                    .or_insert_with(|| self.body.marked(self.marks, at))
    }

    /// The same as a share of the way from the first corner.
    fn crossing(&mut self, from: Vec3, to: Vec3) -> f32 {
        let marked = self.is_on(from);
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..CLOSER {
            let share = (low + high) / 2.0;
            match self.body.marked(self.marks, from.lerp(to, share)) == marked {
                true => low = share,
                false => high = share,
            }
        }
        (low + high) / 2.0
    }

    /// Where the marking's edge crosses the side between these two corners, one of them
    /// marked: the same place whichever is given first.
    fn edge(&mut self, a: Corner, b: Corner) -> Corner {
        let first = a.at.to_array() < b.at.to_array();
        let (from, to) = if first { (a, b) } else { (b, a) };
        let side = [key(from.at), key(to.at)];
        if let Some(edge) = self.edges.get(&side) {
            return *edge;
        }
        let dot = self.dots.edge(from.at, to.at);
        let share = dot.unwrap_or_else(|| self.crossing(from.at, to.at));
        let edge = Corner {
            at: from.at.lerp(to.at, share),
            out: from.out.lerp(to.out, share).normalize_or_zero(),
        };
        self.edges.insert(side, edge);
        edge
    }
}
