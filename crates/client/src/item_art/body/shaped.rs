//! A piece of a body: its triangles, and for a piece shaded smooth (an animal's) which
//! way is out of it at each corner. Everything else is faceted: no normals here, each
//! face lit by its own (`mesh_of`).

use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use super::Triangle;

#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::item_art) struct Shaped {
    pub(in crate::item_art) triangles: Vec<Triangle>,
    /// One for each triangle, or none at all for a faceted piece.
    pub(in crate::item_art) normals: Vec<Triangle>,
    /// One for each triangle of a piece in more than one colour, or none at all.
    pub(in crate::item_art) colours: Vec<[u8; 3]>,
}

/// Faces meeting at less than this (its cosine: about 60°) are shaded as one surface.
const CREASE: f32 = 0.5;
/// How close corners are to be one, in parts of a millimetre.
const WELD: f32 = 10.0;

impl From<Vec<Triangle>> for Shaped {
    /// A faceted piece.
    fn from(triangles: Vec<Triangle>) -> Self {
        Shaped {
            triangles,
            ..Self::default()
        }
    }
}

impl Shaped {
    pub(super) fn with_normals(triangles: Vec<Triangle>, normals: Vec<Triangle>) -> Self {
        debug_assert_eq!(triangles.len(), normals.len());
        Shaped {
            triangles,
            normals,
            colours: Vec::new(),
        }
    }

    pub(in crate::item_art) fn is_empty(&self) -> bool {
        self.triangles.is_empty()
    }

    pub(in crate::item_art) fn corners(&self) -> impl Iterator<Item = &Vec3> {
        self.triangles.iter().flatten()
    }

    /// Adds triangles with hard edges (a hoof, a horn) to a smooth piece.
    pub(super) fn add_hard(&mut self, triangles: Vec<Triangle>) {
        self.normals.extend(
            triangles
                .iter()
                .map(|face| [facing(face).normalize_or(Vec3::Z); 3]),
        );
        self.triangles.extend(triangles);
    }

    /// Adds triangles shaded across their edges, but for sharp ones, to a smooth piece.
    pub(super) fn add_smooth(&mut self, triangles: Vec<Triangle>) {
        let key = |corner: &Vec3| (*corner * WELD).round().as_ivec3().to_array();
        let mut meeting: HashMap<[i32; 3], Vec<Vec3>> = HashMap::new();
        for face in &triangles {
            // Its way out and size together: bigger faces count for more.
            let facing = facing(face);
            for corner in face {
                meeting.entry(key(corner)).or_default().push(facing);
            }
        }
        self.normals.extend(triangles.iter().map(|face| {
            let own = facing(face).normalize_or(Vec3::Z);
            face.map(|corner| {
                (meeting[&key(&corner)].iter())
                    .filter(|other| other.dot(own) >= other.length() * CREASE)
                    .sum::<Vec3>()
                    .normalize_or(own)
            })
        }));
        self.triangles.extend(triangles);
    }

    /// Colours what was added since the last time, making it a piece in more than one.
    pub(super) fn paint(&mut self, colour: [u8; 3]) {
        self.colours.resize(self.triangles.len(), colour);
    }

    /// Adds a smooth piece in a colour of its own to one in more than one.
    pub(super) fn add_painted(&mut self, piece: Shaped, colour: [u8; 3]) {
        self.triangles.extend(piece.triangles);
        self.normals.extend(piece.normals);
        self.paint(colour);
    }

    /// Adds a smooth piece to another.
    pub(super) fn add_shaped(&mut self, piece: Shaped) {
        self.triangles.extend(piece.triangles);
        self.normals.extend(piece.normals);
    }

    /// Adds a smooth piece and the same on the other side of the body.
    pub(super) fn add_both(&mut self, piece: Shaped) {
        let over = |[a, b, c]: &Triangle| [a, c, b].map(|at| Vec3::new(-at.x, at.y, at.z));
        self.triangles.extend(piece.triangles.iter().map(over));
        self.normals.extend(piece.normals.iter().map(over));
        self.triangles.extend(piece.triangles);
        self.normals.extend(piece.normals);
    }

    /// Every corner turned and then moved (and scaled alike every way).
    pub(in crate::item_art) fn placed(mut self, turn: Quat, place: impl Fn(Vec3) -> Vec3) -> Self {
        for corner in self.triangles.iter_mut().flatten() {
            *corner = place(turn * *corner);
        }
        for normal in self.normals.iter_mut().flatten() {
            *normal = turn * *normal;
        }
        self
    }

    pub(in crate::item_art) fn mesh(&self) -> Mesh {
        let mesh = mesh_with(&self.triangles, &self.normals);
        match self.colours.is_empty() {
            true => mesh,
            false => mesh.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.painted()),
        }
    }

    /// Each corner's colour, for a piece in more than one.
    pub(in crate::item_art) fn painted(&self) -> Vec<[f32; 4]> {
        let light = |[r, g, b]: [u8; 3]| Color::srgb_u8(r, g, b).to_linear().to_f32_array();
        (self.colours.iter())
            .flat_map(|colour| [light(*colour); 3])
            .collect()
    }
}

/// Out of a face, as long as twice its size.
fn facing([a, b, c]: &Triangle) -> Vec3 {
    (*b - *a).cross(*c - *a)
}

/// A flat-faced mesh of these triangles, as weapons' are.
pub(in crate::item_art) fn mesh_of(triangles: &[Triangle]) -> Mesh {
    mesh_with(triangles, &[])
}

/// A mesh of these triangles with these ways out of their corners, or flat-faced with
/// none.
pub(in crate::item_art) fn mesh_with(triangles: &[Triangle], smooth: &[Triangle]) -> Mesh {
    let positions: Vec<[f32; 3]> = triangles.iter().flatten().map(Vec3::to_array).collect();
    let normals: Vec<[f32; 3]> = match smooth.is_empty() {
        true => (triangles.iter())
            .flat_map(|face| [facing(face).normalize_or(Vec3::Z).to_array(); 3])
            .collect(),
        false => smooth.iter().flatten().map(Vec3::to_array).collect(),
    };
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}
