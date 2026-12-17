//! The script a hireling's gear suits, shown on the board. Companions plan
//! PR 12 works out the default from skills and spells as well.

use crate::companion::Script;
use crate::item::ItemKind;
use crate::mob::Spawn;
use crate::sheet::Attribute;

/// A ranged weapon: Archer; a shield: Guardian; a light blade: Skirmisher; a
/// heavy weapon: Berserker; else Caster when their Intellect is above their
/// Strength, Guardian otherwise. Never Healer: that needs healing spells.
pub fn suited_script(body: &Spawn) -> Script {
    use ItemKind::*;
    let has = |kinds: &[ItemKind]| body.gear.iter().any(|(kind, _)| kinds.contains(kind));
    if has(&[Bow, Crossbow, Sling, Blowgun, SpearThrower, ThrowingDart]) {
        Script::Archer
    } else if has(&[Shield]) {
        Script::Guardian
    } else if has(&[Knife, Dagger, ShortSword]) {
        Script::Skirmisher
    } else if has(&[
        Polearm, Hammer, Axe, Flail, Longsword, Mace, Club, Spear, Sword,
    ]) {
        Script::Berserker
    } else if body.attributes.get(Attribute::Intellect) > body.attributes.get(Attribute::Strength) {
        Script::Caster
    } else {
        Script::Guardian
    }
}
