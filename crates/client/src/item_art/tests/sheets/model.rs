//! A look's meshes as the game is given them, posed as its joints would pose them.

use std::hash::{DefaultHasher, Hash, Hasher};

use bevy::mesh::{MeshVertexAttribute, VertexAttributeValues};
use bevy::prelude::*;

use crate::animation::{Moment, joints_for_tests};
use crate::common::rig::JointRole;
use crate::common::{ModelMaterial, TokenModel};
use shared::body::{Frame, HEAD_RINGS, Joint, Layout, Side};

use crate::item_art::body::HeadAxes;
use crate::item_art::{CreatureModels, Look};

/// A built model with what its handles stand for.
pub(in crate::item_art::tests) struct Built {
    model: TokenModel,
    meshes: Assets<Mesh>,
    materials: Assets<ModelMaterial>,
}

/// One triangle to draw: its corners, which way each faces, and its colour.
pub(in crate::item_art::tests) struct Face {
    pub(in crate::item_art::tests) corners: [Vec3; 3],
    pub(in crate::item_art::tests) normals: [Vec3; 3],
    pub(in crate::item_art::tests) colour: Vec3,
}

pub(in crate::item_art::tests) fn built(look: &Look) -> Built {
    let (mut meshes, mut materials) = (Assets::default(), Assets::default());
    let mut binds = Assets::default();
    let model = CreatureModels::default()
        .model(look, &mut meshes, &mut materials, &mut binds)
        .expect("a body");
    // Three corners to a triangle, in order, whether or not it shares them.
    for (mesh, _) in &model.0.parts {
        meshes.get_mut(mesh).expect("built").duplicate_vertices();
    }
    Built {
        model,
        meshes,
        materials,
    }
}

impl Built {
    pub(in crate::item_art::tests) fn triangles(&self) -> usize {
        // Less the three of no size that set each mesh's bounds.
        (self.model.0.parts.iter())
            .map(|(mesh, _)| self.meshes.get(mesh).expect("built").count_vertices() / 3 - 3)
            .sum()
    }

    /// A number for every corner's place and way out, in order.
    pub(in crate::item_art::tests) fn fingerprint(&self) -> u64 {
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

    /// How much of the wings' outline grows inwards at a moment, as a share of all of it.
    pub(in crate::item_art::tests) fn wings_inside_out(&self, moment: Moment) -> f32 {
        let rig = &self.model.0.rig;
        let joints = joints_for_tests(rig, moment);
        let mut hull = self.meshes.get(&self.model.0.hull).expect("built").clone();
        hull.duplicate_vertices();
        let moves = moved_by(&hull, &joints);
        let Some(VertexAttributeValues::Uint16x4(with)) =
            hull.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
        else {
            panic!("no joints");
        };
        let places = vec3s(&hull, Mesh::ATTRIBUTE_POSITION);
        let normals = vec3s(&hull, Mesh::ATTRIBUTE_NORMAL);
        let (mut inwards, mut all) = (0.0, 0.0);
        for at in (0..places.len()).step_by(3) {
            let feathered = |at: usize| {
                let joint = &rig.joints[usize::from(with[at][1])];
                matches!(joint.role, JointRole::Feathered(_))
            };
            if !(at..at + 3).all(feathered) {
                continue;
            }
            let [a, b, c] = [0, 1, 2].map(|c| moves[at + c].transform_point3(places[at + c]));
            let out: Vec3 = (at..at + 3)
                .map(|at| moves[at].transform_vector3(normals[at]))
                .sum();
            let facing = (b - a).cross(c - a);
            all += facing.length();
            if facing.dot(out) < 0.0 {
                inwards += facing.length();
            }
        }
        inwards / all
    }

    /// Every triangle, at a moment.
    pub(in crate::item_art::tests) fn faces(&self, moment: Moment) -> Vec<Face> {
        let joints = joints_for_tests(&self.model.0.rig, moment);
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
pub(in crate::item_art::tests) fn head_of(look: &Look) -> Option<(Vec3, f32)> {
    let Look::Body { layout, .. } = look else {
        return face_of(look);
    };
    let shape = layout.head.shape?;
    let (back, nose) = (shape.rings[0].along, shape.rings[HEAD_RINGS - 1].along);
    let middle = HeadAxes::of(layout, &shape).at((back + nose) as f32 / 2.0, 0.0, 0.0);
    Some((middle, (nose - back + layout.parts.ears) as f32 * 1.35))
}

/// The same for a people's head, down to its collar.
fn face_of(look: &Look) -> Option<(Vec3, f32)> {
    let (middle, size, frame) = between(look, [Joint::Chin, Joint::Crown])?;
    let high = (frame.height - frame.chin) as f32 * size;
    Some((middle - Vec3::Y * high * 0.08, high * 1.55))
}

/// The middle of a people's body from its knees to its chin and how far across a
/// picture of that is, in the size its model is at (a person's, whatever the kind).
pub(in crate::item_art::tests) fn trunk_of(look: &Look) -> Option<(Vec3, f32)> {
    let Look::Character { kind, .. } = look else {
        return None;
    };
    let (frame, offset) = Layout::of(*kind)?.worn_frame()?;
    // Models stand at their kind's own height, frames at a person's.
    let size = Frame::usual_height(*kind) as f32 / frame.height as f32;
    let (low, high) = (frame.knee as f32, frame.chin as f32);
    let middle = Vec3::new(0.0, (low + high) / 2.0 + offset[1] as f32, offset[2] as f32);
    Some((middle * size, (high - low) * size * 1.02))
}

/// The middle of a people's right or left hand and how far across a picture of it is.
pub(in crate::item_art::tests) fn hand_of(look: &Look, right: bool) -> Option<(Vec3, f32)> {
    let side = if right { Side::Right } else { Side::Left };
    let ends = [Joint::Wrist(side), Joint::Fingertips(side)];
    let (middle, size, frame) = between(look, ends)?;
    Some((middle, frame.hand_length as f32 * size * 1.9))
}

/// The same between a people's feet.
pub(in crate::item_art::tests) fn foot_of(look: &Look) -> Option<(Vec3, f32)> {
    let ends = [Joint::Ankle(Side::Right), Joint::Toes(Side::Left)];
    let (middle, size, frame) = between(look, ends)?;
    Some((middle, frame.foot_length as f32 * size * 1.7))
}

/// The point between two of a people's joints, in the size its model is at, with that
/// size and its frame.
fn between(look: &Look, ends: [Joint; 2]) -> Option<(Vec3, f32, Frame)> {
    let Look::Character { kind, .. } = look else {
        return None;
    };
    let (frame, offset) = Layout::of(*kind)?.worn_frame()?;
    let size = Frame::usual_height(*kind) as f32 / frame.height as f32;
    let [from, to] = ends.map(|joint| IVec3::from(frame.joint(joint)).as_vec3());
    let middle = (from + to) / 2.0 + IVec3::from(offset).as_vec3();
    Some((middle * size, size, frame))
}
