//! What makes each kind of bird look like itself: a row a kind of its build, beak, eyes,
//! legs, tail and wings, over what its layout says of its size and stance
//! (`shared::body`). Only for looks: nothing here moves where a bird is or how far it
//! reaches.

use shared::body::{Layout, Wings};
use shared::creature::CreatureKind;

use super::bat::BAT;

mod kept;
mod prey;
mod swan;
mod water;
mod wild;

pub(in crate::item_art) struct Kind {
    pub(in crate::item_art::body) body: Build,
    pub(super) beak: Beak,
    pub(super) eye: Eye,
    /// Pale down in a ring round the foot of a bare neck (`ruff.rs`).
    pub(super) ruff: Option<[u8; 3]>,
    /// Bare skin from the bill to the eyes (`mask.rs`).
    pub(super) mask: Option<[u8; 3]>,
    pub(super) legs: Legs,
    pub(super) tail: Tail,
    pub(super) wing: Wing,
}

/// The skin's shape, in shares of what the layout alone gives.
#[derive(Clone, Copy)]
pub(in crate::item_art::body) struct Build {
    /// How deep the breast is, and how much of that is at its very front.
    pub(in crate::item_art::body) breast: f32,
    pub(in crate::item_art::body) chesty: f32,
    pub(in crate::item_art::body) wide: f32,
    /// How thick the neck is, how wide where it leaves the breast (as a share of it)
    /// and how fast it thins from there.
    pub(in crate::item_art::body) neck: f32,
    pub(in crate::item_art::body) root: f32,
    pub(in crate::item_art::body) taper: f32,
    /// How shaggy its throat is, in the neck's thickness.
    pub(in crate::item_art::body) throat: f32,
    /// How high its back is, heaped with the feathers its folded wings lie on.
    pub(in crate::item_art::body) back: f32,
    /// How far the neck bends in an S, as a share of its length.
    pub(in crate::item_art::body) sway: f32,
    /// The skull's width, its height above its line and how full its brow is.
    pub(in crate::item_art::body) skull: [f32; 3],
    /// How far down its legs its feathers go: 0 to the hock, 1 to the toes.
    pub(in crate::item_art::body) boots: f32,
}

/// A beak, in shares of the head's length.
#[derive(Clone, Copy)]
pub(super) struct Beak {
    pub(super) long: f32,
    pub(super) deep: f32,
    pub(super) wide: f32,
    /// How far its tip hooks down over the lower half, in its depth.
    pub(super) hook: f32,
    /// A water bird's: broad and flat to its end.
    pub(super) flat: bool,
    pub(super) colour: [u8; 3],
    pub(super) tip: [u8; 3],
    /// The bare skin round its base, and a knob's colour over it.
    pub(super) cere: Option<[u8; 3]>,
}

#[derive(Clone, Copy)]
pub(super) struct Eye {
    /// Its half length as a share of the head's.
    pub(super) size: f32,
    pub(super) iris: [u8; 3],
    /// Bare skin round it, else dark lids.
    pub(super) ring: Option<[u8; 3]>,
    /// A bird of prey's ridge over it.
    pub(super) brow: bool,
    /// An owl's: both to the front, each in a disc of short feathers.
    pub(super) disc: bool,
}

#[derive(Clone, Copy)]
pub(super) struct Legs {
    pub(super) colour: [u8; 3],
    pub(super) thick: f32,
    /// How long its claws are.
    pub(super) claws: f32,
}

/// A trailing tail.
#[derive(Clone, Copy)]
pub(super) struct Tail {
    pub(super) long: f32,
    /// How wide it is where it leaves the rump, and how far it spreads, in radians each
    /// side.
    pub(super) wide: f32,
    pub(super) spread: f32,
    /// How much shorter its outer feathers are: a wedge, or a fork when less than none.
    pub(super) wedge: f32,
    /// How light its feathers are from their roots to their tips.
    pub(super) light: [u8; 3],
}

#[derive(Clone, Copy)]
pub(super) struct Wing {
    /// How long its bones are.
    pub(super) arm: f32,
    /// Where its longest feathers end when folded, in the back's length behind the hips.
    pub(super) tip: f32,
    /// Where its inner feathers end, along the back: how broad the open wing is.
    pub(super) broad: f32,
    /// How rounded its end is: 0 a point.
    pub(super) round: f32,
    /// How deep the gaps are between the feathers at its end, as fingers.
    pub(super) fingers: f32,
    /// How far back the open hand is swept, over the usual.
    pub(super) swept: f32,
    /// Two dark bars over the folded wing.
    pub(super) bars: bool,
    /// Its feathers, and its tail's, all but as light as its body.
    pub(super) even: bool,
}

impl Build {
    /// How much deeper the breast is this far along the back.
    pub(in crate::item_art::body) fn breast_at(&self, along: f32) -> f32 {
        let front = 1.0 - ((along - 0.8) / 0.4).powi(2);
        self.breast * (1.0 + (self.chesty - 1.0) * front.max(0.0))
    }
}

impl Kind {
    /// This bird's; a hen's for a body that is no kind.
    pub(in crate::item_art) fn of(layout: &Layout) -> &'static Kind {
        if layout.parts.wings == Wings::Leather {
            return &BAT;
        }
        match layout.parts.animal {
            Some(CreatureKind::Duck) => &water::DUCK,
            Some(CreatureKind::MuscovyDuck) => &water::MUSCOVY_DUCK,
            Some(CreatureKind::Goose) => &water::GOOSE,
            Some(CreatureKind::MuteSwan) if layout.parts.knob == 0 => &swan::CYGNET,
            Some(CreatureKind::MuteSwan) => &swan::MUTE_SWAN,
            Some(CreatureKind::Turkey) => &kept::TURKEY,
            Some(CreatureKind::Guineafowl) => &kept::GUINEAFOWL,
            Some(CreatureKind::Pigeon) => &kept::PIGEON,
            Some(CreatureKind::Quail) => &kept::QUAIL,
            Some(CreatureKind::Crow) => &wild::CROW,
            Some(CreatureKind::Raven) => &wild::RAVEN,
            Some(CreatureKind::Vulture) => &wild::VULTURE,
            Some(CreatureKind::Hawk) => &prey::HAWK,
            Some(CreatureKind::Eagle) => &prey::EAGLE,
            Some(CreatureKind::Owl) => &prey::OWL,
            _ => &kept::CHICKEN,
        }
    }

    pub(in crate::item_art::body) fn has_ruff(&self) -> bool {
        self.ruff.is_some()
    }

    /// How far back its open hands are swept (`Rig::swept`).
    pub(in crate::item_art) fn swept(&self) -> f32 {
        self.wing.swept
    }
}
