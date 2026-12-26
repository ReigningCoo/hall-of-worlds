//! How much of a gate's shape is drawn.

/// Every moulding, or only those that show from far off.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Detail {
    Near,
    Far,
}
