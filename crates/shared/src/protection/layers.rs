//! A blow meets the armour at its place layer by layer, Outer to Skin: each
//! piece either covers where it lands (by its cover share) and takes its
//! reduction off, or is missed and the blow goes on to the next. So layers add
//! up, and a bare patch lets a blow through to the skin.

use super::made::{Piece, pieces};
use super::reduction::Reduction;
use crate::combat::DamageType;
use crate::creature::{Layer, Location};
use crate::hit_location::HitPart;
use crate::item::Item;
use crate::requirement::{effectiveness, item_requirements};
use crate::rng::Rng;
use crate::sheet::Attributes;

/// One layer of armour over a place: what it takes off (already scaled by how
/// well it works for its wearer) and how much of the place it covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guard {
    pub layer: Layer,
    pub reduction: Reduction,
    pub cover: u32,
}

/// The armour among `worn` over `location`, outermost first. Each piece's
/// reduction is times its "Working at N%" for a wearer with `attributes` (their
/// own with effects, as `requirement::effectiveness` takes them).
pub fn guards_at(worn: &[Item], location: Location, attributes: &Attributes) -> Vec<Guard> {
    guards_where(worn, location, attributes, |piece| piece.cover)
}

/// The armour over one part of a body (`hit_location`), outermost first: as
/// `guards_at` its place, each covering as much of the part as it lies over
/// (`Piece::cover_of`: a vambrace all of the forearm, none of the upper arm).
pub fn guards_on(worn: &[Item], part: &HitPart, attributes: &Attributes) -> Vec<Guard> {
    guards_where(worn, part.location(), attributes, |piece| {
        piece.cover_of(part)
    })
}

fn guards_where(
    worn: &[Item],
    location: Location,
    attributes: &Attributes,
    cover: impl Fn(&Piece) -> u32,
) -> Vec<Guard> {
    let mut guards: Vec<Guard> = Vec::new();
    for item in worn {
        let Some(layer) = item.kind.def().wear.map(|wear| wear.layer) else {
            continue;
        };
        let working = effectiveness(&item_requirements(item), attributes);
        for piece in pieces(item).into_iter().filter(|p| p.location == location) {
            let reduction = Reduction::of(piece.construction, piece.material, item.quality);
            let cover = cover(&piece);
            if cover == 0 {
                continue;
            }
            guards.push(Guard {
                layer,
                reduction: reduction.scaled(working),
                cover,
            });
        }
    }
    // Outer layers first; `Layer` runs from the skin out.
    guards.sort_by_key(|guard| std::cmp::Reverse(guard.layer));
    guards
}

/// What is left of `harm` of this type after the guards, each covering where it
/// lands by a roll against its cover.
pub fn through(guards: &[Guard], kind: DamageType, harm: u64, rng: &mut Rng) -> u64 {
    guards.iter().fold(harm, |harm, guard| {
        if rng.range_u64(0, 1000) < u64::from(guard.cover) {
            taken_off(harm, guard.reduction.of_type(kind))
        } else {
            harm
        }
    })
}

/// What is left on average: each layer's reduction times its cover. For showing
/// and testing; blows use `through`.
pub fn expected_through(guards: &[Guard], kind: DamageType, harm: u64) -> u64 {
    guards.iter().fold(harm, |harm, guard| {
        let average = guard.reduction.of_type(kind) * guard.cover / 1000;
        taken_off(harm, average)
    })
}

fn taken_off(harm: u64, per_mille: u32) -> u64 {
    harm * u64::from(1000 - per_mille.min(1000)) / 1000
}
