//! The script a hireling's gear suits, shown on the board: as
//! `Kit::suits` with no spells, as its magic is rolled from the mob's id,
//! unknown until hired (companions plan PR 12 then adds its spells).

use crate::companion::{Kit, Script};
use crate::mob::Spawn;

/// A ranged weapon: Archer; a shield: Guardian; a light blade: Skirmisher; a
/// heavy weapon: Berserker; else Guardian. Never Healer or Caster: those
/// need spells.
pub fn suited_script(body: &Spawn) -> Script {
    let gear = body.gear.iter().map(|(kind, _)| *kind);
    Kit::of(&body.attributes, gear, []).suits()
}
