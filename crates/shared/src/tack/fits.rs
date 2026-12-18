//! Who may wear tack: beasts (never people, taurs or swimmers) of Small
//! size or larger, as a Tiny one's pouch would hold nothing; a saddle only
//! on the animals people ride or pack.

use super::Tack;
use crate::body::Beast;
use crate::creature::{CreatureKind, Location, Size};
use crate::item::Item;

/// The animals a saddle goes on (owner, 2026-12-17: "something like a
/// horse"): the ridden and pack animals among the kept ones.
pub const SADDLED: [CreatureKind; 8] = [
    CreatureKind::BactrianCamel,
    CreatureKind::Donkey,
    CreatureKind::Dromedary,
    CreatureKind::Horse,
    CreatureKind::Llama,
    CreatureKind::Mule,
    CreatureKind::Reindeer,
    CreatureKind::Yak,
];

/// Whether a `creature` may wear `tack` at all (its body's places are
/// checked as for anything worn).
pub fn may_wear(creature: CreatureKind, tack: Tack) -> bool {
    let beast = Beast::of(creature).is_some() && !crate::swim::swims(creature);
    let size = creature.def().size >= Size::Small;
    beast && size && (tack != Tack::Saddle || SADDLED.contains(&creature))
}

/// Why `creature` can't wear `item`, if it is tack it may not wear: the
/// place it would go, for `WearRefused::WrongBody`.
pub fn refused_for(creature: CreatureKind, item: &Item) -> Option<Location> {
    let tack = item.tack()?;
    if may_wear(creature, tack) {
        return None;
    }
    Some(match tack {
        Tack::Collar => Location::Neck,
        Tack::Belt | Tack::Saddle => Location::Torso,
    })
}
