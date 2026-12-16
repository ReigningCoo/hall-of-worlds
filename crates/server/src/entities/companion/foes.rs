//! The mobs a companion is against, by its stance (owner, 2026-12-16): those
//! going for anyone on its side (its owner, their group, their companions,
//! itself) always; with Assist also whoever its owner goes for; with Free
//! also those its race would fight anyway; with Passive none, only those to
//! keep away from.

use shared::companion::Stance;
use shared::id::Id;

use super::super::Mob;
use super::super::choice::Other;

impl Mob {
    /// Puts a companion's foes in place of what its band would fight
    /// (`find_foes` has just worked those out, kept only for Free).
    pub(in crate::entities) fn companion_foes(&mut self, others: &[Other]) {
        let Some(tie) = self.companion.clone() else {
            return;
        };
        let me = self.id;
        let against = |other: &&Other| {
            other.fights
                && !tie.sides_with(other.id)
                && (other.target).is_some_and(|them| them == me || tie.sides_with(them))
        };
        let threats: Vec<Id> = others
            .iter()
            .filter(against)
            .map(|other| other.id)
            .collect();
        let assisting = (tie.assist).filter(|&id| {
            !tie.sides_with(id) && others.iter().any(|other| other.id == id && other.fights)
        });
        let stance = tie.stance;
        if tie.out {
            self.foes = Default::default();
            return;
        }
        match stance {
            Stance::Passive => {
                self.foes = Default::default();
                self.foes.hunters = threats;
            }
            Stance::Free => {
                let side = |id: &Id| tie.sides_with(*id);
                self.foes.fights.retain(|id| !side(id));
                self.foes.prey.retain(|id| !side(id));
                self.foes.hunters.retain(|id| !side(id));
                add(&mut self.foes.fights, threats.into_iter().chain(assisting));
            }
            Stance::Assist => {
                self.foes = Default::default();
                add(&mut self.foes.fights, threats.into_iter().chain(assisting));
            }
            Stance::Follow | Stance::Stay | Stance::GuardMe => {
                self.foes = Default::default();
                self.foes.fights = threats;
            }
        }
    }
}

/// Adds each of `ids` to `to` once.
fn add(to: &mut Vec<Id>, ids: impl Iterator<Item = Id>) {
    for id in ids {
        if !to.contains(&id) {
            to.push(id);
        }
    }
}
