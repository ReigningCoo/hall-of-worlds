//! Natural armour (weapon damage and armour plan PR 6): a kind's coat
//! (`creature::NaturalArmour`) as the innermost guard on the places it lies on,
//! under anything worn, so a blow meets worn armour first and the coat last.

use super::layers::Guard;
use super::reduction::Reduction;
use crate::creature::{Coat, CreatureKind, Layer};
use crate::hit_location::HitPart;

/// What a coat takes off each damage type, per mille: thin skins a few
/// percent, hides and fleeces about half a leather armour, a shell more. Fleece
/// and shaggy coats are best against blunt blows, scales and shells against
/// cuts. First guesses, to balance by playing.
pub const fn coat_reduction(coat: Coat) -> Reduction {
    match coat {
        Coat::ToughSkin => Reduction::new(40, 30, 20),
        Coat::FineScales => Reduction::new(60, 40, 10),
        Coat::Feathers => Reduction::new(60, 20, 50),
        Coat::Fur => Reduction::new(80, 30, 60),
        Coat::Shaggy => Reduction::new(120, 40, 120),
        Coat::Fleece => Reduction::new(120, 50, 180),
        Coat::Hide => Reduction::new(120, 80, 60),
        Coat::Chitin => Reduction::new(200, 150, 80),
        Coat::Scales => Reduction::new(180, 120, 60),
        Coat::Shell => Reduction::new(300, 250, 150),
    }
}

/// The guard `kind`'s own coat gives on `part`, if it lies there. It counts as
/// the Skin layer and goes after every worn guard (`guards_on`'s, outermost
/// first).
pub fn natural_guard(kind: CreatureKind, part: &HitPart) -> Option<Guard> {
    let armour = kind.natural_armour()?;
    armour.on(part.kind).then(|| Guard {
        layer: Layer::Skin,
        reduction: coat_reduction(armour.coat),
        cover: armour.cover,
        item: None,
        hardness: crate::durability::SOFT,
    })
}
