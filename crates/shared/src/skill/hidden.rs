//! Hidden skills: practised like any other, but never on a list of skills nor
//! changed by dev tools' Learn Skills. Runes are the only ones (owner).

use super::tree::TREE;
use super::{SkillId, Skills};

impl SkillId {
    /// Whether players are never shown it: it or a node above it says so.
    pub fn is_hidden(self) -> bool {
        TREE.nodes[self.index()].hidden
    }

    /// Every node that isn't hidden, parents before their children.
    pub fn shown() -> impl Iterator<Item = Self> {
        Self::all().filter(|id| !id.is_hidden())
    }
}

impl Skills {
    /// Every known node that isn't hidden, parents before their children.
    pub fn known_shown(&self) -> impl Iterator<Item = SkillId> + '_ {
        let known = self.known().map(|(id, _)| id);
        known.filter(|id| !id.is_hidden())
    }

    /// Takes over what `other` has of hidden nodes, in place of its own.
    pub fn take_hidden(&mut self, other: &Self) {
        self.0.retain(|id, _| !id.is_hidden());
        let hidden = other.0.iter().filter(|(id, _)| id.is_hidden());
        self.0.extend(hidden.map(|(&id, &learned)| (id, learned)));
    }
}

#[cfg(test)]
mod tests;
