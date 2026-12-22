//! What a body stands on.

/// What a body stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Feet {
    /// Heels down, as a person's.
    Plantigrade,
    /// On its toes with the heel raised, as a dog's or a lizard's.
    Digitigrade,
    Hooves,
    /// A bird's toes, three forward and one back.
    Talons,
    /// A water bird's: three toes forward joined by webs.
    Webbed,
}

/// What a hoofed animal's feet end in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Toes {
    /// One round hoof, as a horse's.
    One,
    /// Two claws: a cow's, a pig's or a deer's cloven hooves.
    Two,
    /// Two toes on a broad soft pad, as a camel's.
    Pads,
}
