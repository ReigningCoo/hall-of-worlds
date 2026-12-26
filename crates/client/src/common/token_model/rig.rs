//! A creature model's skeleton (`Rig`): its joints, each turning the bone that
//! starts there and everything beyond it. Built by `item_art` from the body's layout;
//! `view3d` gives every token its own joint entities, and animation turns them.

use bevy::prelude::*;
use shared::body::{Role, Side};

pub use super::posture::Posture;

/// What a joint's bone is for, so poses can find the legs, arms and the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JointRole {
    Trunk,
    Neck,
    Head,
    Tail,
    /// A limb's bone, by the limb's role (arm, wing-arm, the kinds of leg).
    Limb(Role),
    /// A bone of a folded wing (a bird's, a bat's, a dragon's), or its feathers or skin: only they
    /// move with it.
    Feathered(WingBone),
}

/// What of a bird's wing a joint turns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WingBone {
    /// From the shoulder to the elbow.
    Arm,
    /// From the elbow to the wrist.
    Forearm,
    /// From the wrist to the hand's end, with the feathers at the wing's tip.
    Hand,
    /// The feathers at the elbow, and those at the wrist: the ones between go by both.
    Inner,
    Outer,
    /// One of the fingers of a leather wing beside four legs, from its front edge; its
    /// `Inner` is the fold of skin at the elbow.
    Finger(u8),
}

/// One joint: where its bone starts (the point it turns about) and ends, in the
/// model's millimetres in its rest pose.
#[derive(Clone, Debug, PartialEq)]
pub struct RigJoint {
    /// The body part its bone is (`item_art`'s `BodyPart` numbers; a tail's past
    /// them), as on `ATTRIBUTE_BODY_PART`.
    pub part: u32,
    /// The joint it hangs from, by index; `None` for the root (the trunk).
    pub parent: Option<usize>,
    pub from: Vec3,
    pub to: Vec3,
    pub role: JointRole,
    /// A limb's side.
    pub side: Option<Side>,
    /// Which bone of its limb or tail it is, from the body out.
    pub bone: usize,
    /// Which of several limbs of the same role on the same side (a spider's legs), or of
    /// several pairs of wings, from the front.
    pub nth: usize,
    /// On a taur's upper body.
    pub upper: bool,
}

impl RigJoint {
    /// Its name for the debug API: `trunk` (`trunk.1` on, a snake's), `neck`,
    /// `head`, `tail.1`, `wing.left.arm` (`forearm`, `hand`, `inner`, `outer`,
    /// `finger0` on; `wing.left.1.arm` for a second pair's),
    /// `arm.left.1` (the forearm, turning at the elbow), `jointedleg.right.0.2`
    /// for one of several legs; `upper.` first on a taur's upper body.
    #[allow(dead_code, reason = "used by client.pose; animation (PR 2) next")]
    pub fn name(&self) -> String {
        let body = match self.role {
            JointRole::Trunk if self.bone > 0 => format!("trunk.{}", self.bone),
            JointRole::Trunk => "trunk".to_string(),
            JointRole::Neck => "neck".to_string(),
            JointRole::Head => "head".to_string(),
            JointRole::Tail => format!("tail.{}", self.bone),
            JointRole::Feathered(bone) => {
                let side = if self.side == Some(Side::Left) {
                    "left"
                } else {
                    "right"
                };
                let bone = match bone {
                    WingBone::Finger(nth) => format!("finger{nth}"),
                    bone => format!("{bone:?}").to_lowercase(),
                };
                match self.nth {
                    0 => format!("wing.{side}.{bone}"),
                    nth => format!("wing.{side}.{nth}.{bone}"),
                }
            }
            JointRole::Limb(role) => {
                let role = format!("{role:?}").to_lowercase();
                let side = match self.side {
                    Some(Side::Left) => "left",
                    _ => "right",
                };
                match self.nth {
                    0 => format!("{role}.{side}.{}", self.bone),
                    nth => format!("{role}.{side}.{nth}.{}", self.bone),
                }
            }
        };
        match self.upper {
            true => format!("upper.{body}"),
            false => body,
        }
    }
}

/// A model's joints, parents always before their children, the root first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rig {
    pub joints: Vec<RigJoint>,
    /// Four legs on flat soles (a bear's): it ambles, each side's legs nearly
    /// together, its head swinging.
    pub amble: bool,
    /// Legs sprawling out to the sides (a crocodile's or a tortoise's): it walks low,
    /// in diagonal pairs, swinging from side to side.
    pub sprawl: bool,
    /// No legs, its trunk a chain of bones lying along the ground (a snake's):
    /// it slithers, a wave running back along it.
    pub slither: bool,
    /// A dragon with no legs, which slithers too, but is far too heavy to move as a
    /// snake does (`animation`'s `wyrm`).
    pub wyrm: bool,
    /// A long body on legs (`Parts::winds`), its trunk a chain of bones as a snake's: it
    /// winds as it goes, and through the air.
    pub winds: bool,
    /// A fish's (`Parts::fins`), its trunk a chain of bones as a snake's: it
    /// swims, a wave growing towards its tail.
    pub swims: bool,
    /// No limbs or head, all one jelly (an ooze's or a slime's): it wobbles.
    pub jelly: bool,
    /// Hovering above the ground (a floating eye's): it bobs.
    pub floating: bool,
    /// How high the top of its back is, in millimetres, for what ends on its back when
    /// it dies (an insect, a spider, a scorpion).
    pub on_its_back: Option<f32>,
    /// How high its belly is as it stands, in millimetres, for what drops onto it when it
    /// dies (a drider, a scorpion man).
    pub on_its_belly: Option<f32>,
    /// Its forelegs are its wings (a wyvern's): their first two bones are the wings' arms
    /// and forearms, with fingers hanging from them (`Rig::wing_bone`).
    pub wings_walked: bool,
    /// How far back a bird sweeps its open wings' ends, over the usual.
    pub swept: f32,
    /// How it carries itself, over whatever it does.
    pub posture: Posture,
}

impl Rig {
    /// Whether dying leaves it lying as it is rather than tipped onto its side: a snake,
    /// an ooze or a slime, which has no side to tip onto, or an insect or a drider, which
    /// roll over onto their backs or drop onto their bellies by themselves (`animation`).
    pub fn lies_flat(&self) -> bool {
        (self.slither && !self.swims)
            || self.jelly
            || self.on_its_back.is_some()
            || self.on_its_belly.is_some()
    }

    /// How high what lies flat reaches, in millimetres, one `tall` as it stands: one on
    /// its belly as high as the person on it begins.
    pub fn flat_height(&self, tall: f32) -> f32 {
        let hips = (self.joints.iter())
            .find(|joint| joint.upper && joint.role == JointRole::Trunk)
            .map(|joint| joint.from.y);
        match (self.on_its_belly, hips) {
            (Some(belly), Some(hips)) => (hips - belly) * 1.5,
            _ => tall,
        }
    }

    /// Which of a wing's bones a joint is, if any: a foreleg's first two are too, of a
    /// wing that is walked on.
    pub fn wing_bone(&self, at: usize) -> Option<WingBone> {
        let joint = &self.joints[at];
        match (joint.role, joint.bone) {
            (JointRole::Feathered(bone), _) => Some(bone),
            (JointRole::Limb(Role::Foreleg), 0) if self.wings_walked => Some(WingBone::Arm),
            (JointRole::Limb(Role::Foreleg), 1) if self.wings_walked => Some(WingBone::Forearm),
            _ => None,
        }
    }

    /// Whether a joint is a finger or fold of a wing that hangs from a foreleg.
    pub fn hangs_on_leg(&self, at: usize) -> bool {
        self.wings_walked && matches!(self.joints[at].role, JointRole::Feathered(_))
    }

    /// The joint of this bone of the `nth` pair of wings on this side.
    pub fn wing_joint(&self, side: Side, nth: usize, bone: WingBone) -> Option<usize> {
        (0..self.joints.len()).find(|&at| {
            (self.joints[at].side, self.joints[at].nth) == (Some(side), nth)
                && self.wing_bone(at) == Some(bone)
        })
    }

    /// The joint whose bone is this body part.
    pub fn joint_of(&self, part: u32) -> Option<usize> {
        self.joints.iter().position(|joint| joint.part == part)
    }

    /// The joint of this name (`RigJoint::name`).
    #[allow(dead_code, reason = "used by client.pose; animation (PR 2) next")]
    pub fn named(&self, name: &str) -> Option<usize> {
        self.joints.iter().position(|joint| joint.name() == name)
    }

    /// Each joint's place in its parent's space in the rest pose: its bone's start,
    /// less its parent's (joints turn about where their bones start, never turned
    /// at rest).
    pub fn rest_local(&self, at: usize) -> Vec3 {
        let joint = &self.joints[at];
        let parent = joint.parent.map_or(Vec3::ZERO, |up| self.joints[up].from);
        joint.from - parent
    }

    /// What takes the model's points into each joint's own space in the rest pose,
    /// Bevy's inverse bind poses.
    pub fn inverse_binds(&self) -> Vec<Mat4> {
        (self.joints.iter())
            .map(|joint| Mat4::from_translation(-joint.from))
            .collect()
    }
}
