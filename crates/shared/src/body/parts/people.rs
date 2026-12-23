//! Which people a body is, for how it is drawn: its figures (`Frame`, `Proportions`)
//! say how tall and broad it is, and this whose build, face and stance it has.

/// A people with a build and a face of its own; anyone else's is a human's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum People {
    #[default]
    Human,
    Halfling,
    Dwarf,
    Elf,
    Orc,
    Goblin,
    Giant,
    Kobold,
    Lizardfolk,
    Minotaur,
    Birdfolk,
}
