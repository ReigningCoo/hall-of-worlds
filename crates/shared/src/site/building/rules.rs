//! Which version's rules a building is planned by.

/// The rules a building is planned by: a saved one keeps those it was first
/// made with, so none of its cells change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::site) enum Rules {
    /// The current versions'.
    Now,
    /// `FIRST_BUILDING_VERSION`'s and `FIRST_HERBALIST_VERSION`'s: a ruin
    /// checks each floor's stairs on their own, so it may keep floors nobody
    /// can walk to, and a basement whose stairs find no place in a hundred
    /// tries is left out.
    First,
}
