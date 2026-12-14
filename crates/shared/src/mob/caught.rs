//! Wild animals caught in snares (traps plan PR 10): who lives wild on a
//! piece of land and weighs little enough to be caught (`small_game`), and a
//! caught one's gender and looks, rolled from a seed as a wild herd's are
//! (`wild_body`).

use super::looks;
use super::roster::Roster;
use super::wild::Habitat;
use super::wild_looks::wild_looks;
use super::wild_shares::{Around, Form, shares};
use crate::creature::CreatureKind;
use crate::gender::Gender;
use crate::livestock::Carcass;
use crate::rng::Seed;
use crate::sheet::Appearance;

/// The wild forms and feral animals living on `land` that weigh at most
/// `grams`, each with its weight among them (only their shares of the sum
/// matter), only those with a body to butcher (`Carcass::of_kind`). Water
/// birds and those living by people or on cliffs are left out: snares are
/// set on open ground away from both.
pub fn small_game(land: Habitat, grams: u32) -> Vec<(CreatureKind, u64)> {
    let mut game: Vec<(CreatureKind, u64)> = Vec::new();
    // Natives are left out below, so the planet's roster changes nothing.
    for (resident, weight) in shares(land, Around::default(), Roster::EVERY) {
        let heavy = resident.kind.def().weight > grams;
        if resident.form == Form::Native || heavy || Carcass::of_kind(resident.kind).is_none() {
            continue;
        }
        match game.iter_mut().find(|(kind, _)| *kind == resident.kind) {
            Some((_, sum)) => *sum += weight,
            None => game.push((resident.kind, weight)),
        }
    }
    game
}

/// A caught wild `kind`'s gender (never gelded) and looks, from `seed`.
pub fn wild_body(seed: Seed, kind: CreatureKind) -> (Gender, Appearance) {
    let own = |what: i64| seed.at(&[what]);
    let gender = match Gender::rolled(own(61)) {
        Gender::Neutral => [Gender::Male, Gender::Female][(own(63) % 2) as usize],
        gender => gender,
    };
    let rolled = looks(&own, kind, gender).fitted(kind, gender);
    (gender, wild_looks(kind, gender, rolled))
}
