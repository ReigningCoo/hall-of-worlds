//! Wings: arms that are wings, a bird's or a bat's in place of forelegs, or pairs of
//! their own beside four legs, as a dragon's.

/// Wings, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Wings {
    None,
    /// The arms are wings: feathers along them, hands at their tips.
    Arms,
    /// A bird's wings, folded along its sides.
    Folded,
    /// A bat's wings: bare leather stretched over long fingers, folded along
    /// its sides at rest (Bestiary plan PR 18).
    Leather,
    /// This many pairs (one or two) of leather wings standing from the back of a body
    /// with all its legs, each reaching `Parts::wing`: a dragon's (dragons plan).
    Beside(u8),
}

impl Wings {
    /// Wings in place of forelegs, folded along its sides, beating as it flies: a
    /// bird's or a bat's (not arms that are wings, nor wings beside four legs).
    pub fn folding(self) -> bool {
        matches!(self, Wings::Folded | Wings::Leather)
    }

    /// How many pairs of wings it has with bones of their own, that open as it flies.
    pub fn pairs(self) -> usize {
        match self {
            Wings::None | Wings::Arms => 0,
            Wings::Folded | Wings::Leather => 1,
            Wings::Beside(pairs) => usize::from(pairs),
        }
    }

    /// How many pairs it has beside all its legs.
    pub fn beside(self) -> usize {
        match self {
            Wings::Beside(_) => self.pairs(),
            _ => 0,
        }
    }
}
