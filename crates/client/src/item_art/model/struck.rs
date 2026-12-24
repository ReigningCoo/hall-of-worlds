//! Where each place a blow can land (`shared::hit_location`) is on a model: the
//! bones it is on and a box round it, for the flash of a hit there
//! (`common::FlashArea`, drawn by `view3d`).

use shared::body::{Layout, MAX_BONES, MAX_LIMBS, Role, Side};
use shared::hit_location::{Facing, HitPart, PartKind, parts_of};

use super::BodyPart;
use crate::common::FlashArea;
use crate::item_art::body::arthropods::{head_at, is_arthropod};

/// Far enough to leave a box open on that side, in millimetres.
const FAR: i32 = 1_000_000;

/// A spine leaning less than this (degrees) is upright, as `hit_location`'s.
const UPRIGHT_UNDER: i32 = 45;

/// Every place on this body (as built, at its real size) with where it is on the
/// model: a taur's beast's places first, then its person's.
pub(super) fn struck_areas(layout: &Layout) -> Vec<(PartKind, Option<Side>, FlashArea)> {
    let all = parts_of(layout);
    let upper = layout.upper_body();
    let lower = all.len() - upper.as_ref().map_or(0, |upper| parts_of(upper).len());
    all.iter()
        .enumerate()
        .map(|(i, part)| {
            let (body, first) = match &upper {
                Some(upper) if i >= lower => (upper, BodyPart::UPPER),
                _ => (layout, 0),
            };
            (part.kind, part.side, area(body, first, part))
        })
        .collect()
}

/// One place: its heights from `hit_location`, narrowed to its bones and the
/// side, front or back it is on. `first` is the body's first `BodyPart`.
fn area(body: &Layout, first: u32, part: &HitPart) -> FlashArea {
    let mut area = FlashArea {
        parts: [0; 4],
        low: [-FAR, part.low, -FAR],
        high: [FAR, part.high, FAR],
    };
    let spine = &body.spine;
    let upright = spine.pitch < UPRIGHT_UNDER;
    let rear = spine.at(spine.rings[0].along.min(0))[2];
    let front = spine.at(spine.neck_base)[2];
    let quarter = (front - rear).abs() / 4;
    use PartKind as P;
    match part.kind {
        P::Head | P::Face => {
            set(&mut area, first + BodyPart::HEAD);
            // The face the front of the head: a person's in front of the chin, a
            // beast's the half of its head further out.
            let chin = body.chin()[2];
            let middle = match body.head.shape {
                _ if first == 0 && is_arthropod(body) => {
                    head_at(body).map_or(chin, |(_, middle)| middle as i32)
                }
                Some(shape) if body.neck.pitch >= UPRIGHT_UNDER => chin + shape.bounds().1.1,
                _ => chin,
            };
            match part.kind {
                P::Face => area.low[2] = middle,
                _ => area.high[2] = middle,
            }
        }
        P::Neck => set(&mut area, first + BodyPart::NECK),
        P::Chest
        | P::Belly
        | P::Back
        | P::Waist
        | P::Flank
        | P::Rump
        | P::Wing
        | P::Mass
        | P::Eye => {
            set(&mut area, first + BodyPart::TRUNK);
            let middle = spine.at(spine.neck_base / 2)[2];
            match (upright, part.kind, part.facing) {
                (true, _, Facing::Front) => area.low[2] = middle,
                (true, _, Facing::Rear) => area.high[2] = middle,
                (false, P::Chest, _) => area.low[2] = front - quarter,
                (false, P::Rump, _) => area.high[2] = rear + quarter,
                _ => {}
            }
        }
        P::Tail => {
            // No bone of its own: whatever is behind the trunk, at its heights.
            for id in 0..(3 + MAX_LIMBS * MAX_BONES) as u32 {
                set(&mut area, first + id);
            }
            let back = spine.rings.iter().map(|ring| ring.back).max().unwrap_or(0);
            area.high[2] = rear - if upright { back } else { 0 };
        }
        _ => limb_bones(body, first, part, &mut area),
    }
    if let Some(side) = part.side {
        match side.sign() > 0 {
            true => area.low[0] = 0,
            false => area.high[0] = 0,
        }
    }
    area
}

/// Every bone of the limbs on this side whose role has this place.
fn limb_bones(body: &Layout, first: u32, part: &HitPart, area: &mut FlashArea) {
    use PartKind as P;
    let roles: &[Role] = match part.kind {
        P::Shoulder | P::UpperArm | P::Forearm | P::Hand => &[Role::Arm, Role::WingArm],
        P::Thigh | P::Knee | P::Shin | P::Foot => &[Role::Leg],
        P::ForeUpper | P::ForeLower | P::ForeFoot => &[Role::Foreleg],
        P::HindUpper | P::HindLower | P::HindFoot => &[Role::Hindleg],
        _ => &[Role::JointedLeg],
    };
    for (slot, limb) in body.limbs.iter().enumerate() {
        let Some(limb) = limb else {
            continue;
        };
        if roles.contains(&limb.role) && part.side.is_none_or(|side| side == limb.side) {
            for bone in 0..MAX_BONES {
                set(area, first + BodyPart::limb(slot, bone));
            }
        }
    }
}

fn set(area: &mut FlashArea, id: u32) {
    area.parts[(id / 32) as usize] |= 1 << (id % 32);
}

#[cfg(test)]
mod tests;
