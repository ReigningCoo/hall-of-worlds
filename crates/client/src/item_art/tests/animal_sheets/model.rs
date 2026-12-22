//! A look's meshes as the game is given them, posed as its joints would pose them.

use std::hash::{DefaultHasher, Hash, Hasher};

use bevy::mesh::{MeshVertexAttribute, VertexAttributeValues};
use bevy::prelude::*;

use crate::common::{ModelMaterial, TokenModel};
use shared::body::HEAD_RINGS;

use crate::item_art::body::HeadAxes;
use crate::item_art::{CreatureModels, Look};

/// A built model with what its handles stand for.
pub(super) struct Built {
    model: TokenModel,
    meshes: Assets<Mesh>,
    materials: Assets<ModelMaterial>,
}

/// One triangle to draw: its corners, which way each faces, and its colour.
pub(super) struct Face {
    pub(super) corners: [Vec3; 3],
    pub(super) normals: [Vec3; 3],
    pub(super) colour: Vec3,
}

pub(super) fn built(look: &Look) -> Built {
    let (mut meshes, mut materials) = (Assets::default(), Assets::default());
    let mut binds = Assets::default();
    let model = CreatureModels::default()
        .model(look, &mut meshes, &mut materials, &mut binds)
        .expect("a body");
    Built {
        model,
        meshes,
        materials,
    }
}

impl Built {
    pub(super) fn triangles(&self) -> usize {
        // Less the three of no size that set each mesh's bounds.
        (self.model.0.parts.iter())
            .map(|(mesh, _)| self.meshes.get(mesh).expect("built").count_vertices() / 3 - 3)
            .sum()
    }

    /// A number for every corner's place and way out, in order.
    pub(super) fn fingerprint(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        for (mesh, _) in &self.model.0.parts {
            let mesh = self.meshes.get(mesh).expect("built");
            for attribute in [Mesh::ATTRIBUTE_POSITION, Mesh::ATTRIBUTE_NORMAL] {
                for value in vec3s(mesh, attribute) {
                    value.to_array().map(f32::to_bits).hash(&mut hasher);
                }
            }
        }
        hasher.finish()
    }

    /// Every triangle, standing or at a moment of its walk (0 to 1).
    pub(super) fn faces(&self, walking: Option<f32>) -> Vec<Face> {
        let rig = &self.model.0.rig;
        let joints = match walking {
            Some(phase) => crate::animation::walking_joints_for_tests(rig, phase),
            None => vec![Mat4::IDENTITY; rig.joints.len()],
        };
        let mut faces = Vec::new();
        for (mesh, material) in &self.model.0.parts {
            let mesh = self.meshes.get(mesh).expect("built");
            let colour = self.materials.get(material).expect("built").base.base_color;
            let colour = colour.to_linear().to_vec3();
            let places = vec3s(mesh, Mesh::ATTRIBUTE_POSITION);
            let normals = vec3s(mesh, Mesh::ATTRIBUTE_NORMAL);
            let moves = moved_by(mesh, &joints);
            // A piece in more than one colour has each triangle's own.
            let own = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
                Some(VertexAttributeValues::Float32x4(own)) => own.as_slice(),
                _ => &[],
            };
            for at in (0..places.len()).step_by(3) {
                let corners: [Vec3; 3] =
                    std::array::from_fn(|c| moves[at + c].transform_point3(places[at + c]));
                if (corners[1] - corners[0]).cross(corners[2] - corners[0]) == Vec3::ZERO {
                    continue;
                }
                let normals =
                    std::array::from_fn(|c| moves[at + c].transform_vector3(normals[at + c]));
                faces.push(Face {
                    corners,
                    normals,
                    colour: (own.get(at))
                        .map_or(colour, |own| colour * Vec4::from(*own).truncate()),
                });
            }
        }
        faces
    }
}

fn vec3s(mesh: &Mesh, attribute: MeshVertexAttribute) -> Vec<Vec3> {
    let Some(VertexAttributeValues::Float32x3(values)) = mesh.attribute(attribute) else {
        panic!("no such attribute");
    };
    values.iter().copied().map(Vec3::from).collect()
}

/// What moves each of a mesh's points: its joints' matrices by their weights.
fn moved_by(mesh: &Mesh, joints: &[Mat4]) -> Vec<Mat4> {
    let Some(VertexAttributeValues::Uint16x4(with)) = mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
    else {
        panic!("no joints");
    };
    let Some(VertexAttributeValues::Float32x4(weights)) =
        mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
    else {
        panic!("no weights");
    };
    (with.iter().zip(weights))
        .map(|(with, weights)| {
            (with.iter().zip(weights)).fold(Mat4::ZERO, |sum, (&joint, &weight)| {
                sum + joints[joint as usize] * weight
            })
        })
        .collect()
}

/// The middle of a look's measured head and how far across a picture of it is, ears
/// and all.
pub(super) fn head_of(look: &Look) -> Option<(Vec3, f32)> {
    let Look::Body { layout, .. } = look else {
        return None;
    };
    let shape = layout.head.shape?;
    let (back, nose) = (shape.rings[0].along, shape.rings[HEAD_RINGS - 1].along);
    let middle = HeadAxes::of(layout, &shape).at((back + nose) as f32 / 2.0, 0.0, 0.0);
    Some((middle, (nose - back + layout.parts.ears) as f32 * 1.35))
}
