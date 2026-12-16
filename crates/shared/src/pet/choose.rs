//! Which animal a town sells as a pet: one kept in its biome that people
//! keep as pets, the oftener kept more often, else any of them (brought in).
//! Only the server calls it, from a shop's poi.

use crate::climate::Biome;
use crate::livestock::{Class, Livestock, LivestockDef, Often};
use crate::rng::Seed;

/// Whether `def` is ever sold as a pet: one with a creature kind, and no
/// insect (bees and silkworms are kept as hives and trays).
pub fn sold(def: &LivestockDef) -> bool {
    def.kind.is_some() && def.class != Class::Insect
}

/// One animal for a pet sold in a town in `biome`, from `seed`.
pub fn animal_for(biome: Biome, seed: Seed) -> Option<&'static LivestockDef> {
    let mut rng = seed.derive("pet animal").rng();
    let sold: Vec<_> = Livestock::built_in()
        .iter()
        .filter(|def| sold(def))
        .collect();
    let kept: Vec<_> = (sold.iter().copied())
        .filter(|def| def.kept.contains(&biome))
        .collect();
    let choices = match kept.is_empty() {
        true => sold,
        false => kept,
    };
    if choices.is_empty() {
        return None;
    }
    let weighted: Vec<_> = (choices.iter().enumerate())
        .map(|(at, def)| (at, weight(def)))
        .collect();
    Some(choices[rng.pick_weighted(&weighted)])
}

/// How often an animal is sold, by how often it is kept as a pet.
fn weight(def: &LivestockDef) -> u64 {
    match def.pet.often {
        Often::VeryCommon => 8,
        Often::Common => 4,
        Often::Occasional => 2,
        Often::Rare => 1,
    }
}
