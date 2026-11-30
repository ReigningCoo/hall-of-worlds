//! How high and how far an attacker's blows reach, from its body: a person
//! strikes from the shoulder with an arm's length, a beast with no arms from
//! its neck with its head.

use crate::body::{Layout, Role};
use crate::creature::CreatureKind;

/// An attacker's body as far as where its blows can land goes, in millimetres
/// above its own ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Striker {
    /// Where blows start: the shoulder, or the neck's top.
    pub shoulder: i32,
    /// How far they reach from there with nothing in hand: the arm, or the head
    /// on its neck.
    pub arm: i32,
    /// How low it can bring its shoulders by bending: its hips. Below them is
    /// out of its natural reach.
    pub hip: i32,
    /// The top of its head.
    pub crown: i32,
}

impl Striker {
    /// A kind's at its usual size; `None` for a kind not laid out.
    pub fn of_kind(kind: CreatureKind) -> Option<Striker> {
        Layout::at_size(kind).map(|layout| Striker::of(&layout))
    }

    /// A body's (at its real size): a taur's from its person's arms.
    pub fn of(layout: &Layout) -> Striker {
        let body = layout.upper_body().unwrap_or(*layout);
        let chin = body.chin()[1];
        let crown = chin + body.head.length.max(0);
        let arm = body
            .limbs()
            .find(|limb| matches!(limb.role, Role::Arm | Role::WingArm))
            .map(|limb| {
                let length = limb.bones.iter().flatten().map(|bone| bone.span).sum();
                (body.root(limb)[1], length)
            });
        match arm {
            Some((shoulder, length)) => Striker {
                shoulder,
                arm: length,
                hip: body.spine.base[1],
                crown,
            },
            // A beast strikes with its head (and teeth, horns or beak) on its
            // neck, which it can bring down to the ground.
            None => Striker {
                shoulder: layout.spine.neck_root()[1],
                arm: (layout.neck.length + layout.head.length).max(0),
                hip: 0,
                crown,
            },
        }
    }
}
