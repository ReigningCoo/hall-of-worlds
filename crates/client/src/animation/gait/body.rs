//! What a rig has to walk with, found from its joints' roles: its legs and arms as
//! chains of joints, its neck, head and tail, and whether it is a bird, a
//! snake or a fish (its trunk's chain).

use bevy::prelude::*;
use shared::body::{Role, Side};

use crate::animation::wyrm::{Bones, wave_length};
use crate::common::Rig;
use crate::common::rig::JointRole;

/// One limb's joints, from the body out.
#[derive(Clone, Debug)]
pub(in crate::animation) struct Chain {
    pub joints: Vec<usize>,
    pub role: Role,
    pub side: Side,
    /// Which of several limbs of this role on this side, from the front.
    pub nth: usize,
    /// On a taur's upper body.
    pub upper: bool,
    /// A beast's leg sprawling out to the side (`Rig::sprawl`).
    pub sprawl: bool,
    /// How far the limb reaches: a hanging leg's height from hip to foot, a
    /// spreading leg's reach out along the ground, in millimetres.
    pub reach: f32,
    /// Which way it points from where it starts to its end, on the ground for
    /// spreading legs (straight down for hanging ones).
    pub out: Vec3,
}

impl Chain {
    /// A leg that sprawls out to the side (a spider's or an insect's, a reptile's),
    /// rather than hanging under the body.
    pub fn spreads(&self) -> bool {
        self.role == Role::JointedLeg || self.sprawl
    }

    /// Left 0, right 1.
    pub fn side_index(&self) -> usize {
        match self.side {
            Side::Left => 0,
            _ => 1,
        }
    }
}

/// A rig sorted out for walking.
#[derive(Clone, Debug, Default)]
pub(in crate::animation) struct Body {
    pub legs: Vec<Chain>,
    pub arms: Vec<Chain>,
    pub necks: Vec<usize>,
    pub heads: Vec<usize>,
    pub tail: Vec<usize>,
    /// Its tail trails behind it, rather than curling up over its back (a scorpion's).
    pub trails: bool,
    /// A taur's upper trunk.
    pub upper_trunk: Option<usize>,
    /// Two legs and no hands: it walks as a bird, its head bobbing.
    pub bird: bool,
    /// How far its walking legs reach, on average (`Chain::reach`), in millimetres.
    pub reach: f32,
    /// Four legs on flat soles: an amble (`Rig::amble`).
    pub amble: bool,
    /// Legs out to the sides: diagonal pairs, swinging from side to side (`Rig::sprawl`).
    pub sprawl: bool,
    /// No legs: it slithers (`Rig::slither`), bending at `coils`.
    pub slither: bool,
    /// Long, on four legs: its trunk winds between them (`Rig::winds`), at `coils`.
    pub winds: bool,
    /// A fish: it swims (`Rig::swims`), bending at `coils` most near its tail.
    pub swims: bool,
    /// An ooze or a slime: no bones to bend, it wobbles (`Rig::jelly`).
    pub jelly: bool,
    /// Hovering (a floating eye): it bobs (`Rig::floating`).
    pub floating: bool,
    /// A snake's (or a long dragon's) trunk bones behind the root, front to back.
    pub coils: Vec<usize>,
    /// How far a snake goes while one of its waves passes down it, in millimetres.
    pub wave: Option<f32>,
}

impl Body {
    pub fn of(rig: &Rig) -> Body {
        let mut body = Body {
            amble: rig.amble,
            sprawl: rig.sprawl,
            slither: rig.slither,
            winds: rig.winds,
            swims: rig.swims,
            jelly: rig.jelly,
            floating: rig.floating,
            ..Body::default()
        };
        for (at, joint) in rig.joints.iter().enumerate() {
            match joint.role {
                JointRole::Trunk if joint.upper => body.upper_trunk = Some(at),
                JointRole::Trunk if joint.bone > 0 => body.coils.push(at),
                JointRole::Trunk => {}
                JointRole::Neck => body.necks.push(at),
                JointRole::Head => body.heads.push(at),
                JointRole::Tail => body.tail.push(at),
                // Wings stay folded as they are.
                JointRole::Limb(Role::WingArm) | JointRole::Feathered(_) => {}
                JointRole::Limb(role) => {
                    let side = joint.side.unwrap_or(Side::Left);
                    let list = match role {
                        Role::Arm => &mut body.arms,
                        _ => &mut body.legs,
                    };
                    let found = list.iter_mut().find(|chain| {
                        (chain.role, chain.side, chain.nth, chain.upper)
                            == (role, side, joint.nth, joint.upper)
                    });
                    match found {
                        Some(chain) => chain.joints.push(at),
                        None => list.push(Chain {
                            joints: vec![at],
                            role,
                            side,
                            nth: joint.nth,
                            upper: joint.upper,
                            sprawl: rig.sprawl && matches!(role, Role::Foreleg | Role::Hindleg),
                            reach: 0.0,
                            out: Vec3::NEG_Y,
                        }),
                    }
                }
            }
        }
        if let (Some(&root), Some(&tip)) = (body.tail.first(), body.tail.last()) {
            body.trails = rig.joints[tip].to.z < rig.joints[root].from.z;
        }
        for chain in body.legs.iter_mut().chain(body.arms.iter_mut()) {
            measure(chain, rig);
        }
        // Two legs and no hands (a bird's wings are not limbs; a winged person's are
        // wing-arms).
        body.bird = body.arms.is_empty()
            && body.legs.len() == 2
            && body.legs.iter().all(|leg| leg.role == Role::Leg);
        let walking: Vec<f32> = (body.legs.iter())
            .filter(|leg| !leg.upper)
            .map(|leg| leg.reach)
            .collect();
        body.reach = match walking.is_empty() {
            // A fish's stroke is a half of its trunk; a snake's wave a third.
            true if body.swims => trunk_length(rig) / 4.0,
            true if body.slither => trunk_length(rig) / 6.0,
            true => 400.0,
            false => walking.iter().sum::<f32>() / walking.len() as f32,
        };
        body.wave = (body.slither && !body.swims).then(|| {
            let tail = length_of(rig, JointRole::Tail);
            match Bones::of(rig) {
                Some(bones) => wave_length(&bones),
                None => super::slither::wave_length(trunk_length(rig) + tail),
            }
        });
        body
    }
}

/// How long the trunk's bones are together, in millimetres.
fn trunk_length(rig: &Rig) -> f32 {
    length_of(rig, JointRole::Trunk).max(1.0)
}

fn length_of(rig: &Rig, role: JointRole) -> f32 {
    (rig.joints.iter())
        .filter(|joint| joint.role == role && !joint.upper)
        .map(|joint| joint.from.distance(joint.to))
        .sum()
}

/// A chain's reach and the way it points, from its first joint to its last bone's end.
fn measure(chain: &mut Chain, rig: &Rig) {
    let first = &rig.joints[chain.joints[0]];
    let last = &rig.joints[chain.joints[chain.joints.len() - 1]];
    let span = last.to - first.from;
    if chain.spreads() {
        let flat = Vec3::new(span.x, 0.0, span.z);
        chain.reach = flat.length().max(1.0);
        chain.out = flat.try_normalize().unwrap_or(Vec3::X);
    } else {
        chain.reach = (first.from.y - last.to.y).max(1.0);
        chain.out = Vec3::NEG_Y;
    }
}
