//! What one of the inn's folk is, kept on its mob (`Mob::inn`).

use shared::mob::Occupation;

/// One of the inn's folk: a patron, one of the staff (minded by
/// `Folk::staff`), or the innkeeper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InnRole {
    Patron {
        /// Where it is going, or sitting.
        aim: Aim,
        /// It has got there and sits (stands) facing its table.
        seated: bool,
    },
    Staff(Job),
    /// Garrick Miller (`garrick.rs`): the instance's own, or one welcoming
    /// a new character.
    Innkeeper,
}

/// What one of the staff does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Job {
    Cook,
    Barkeep,
    Waiter,
    Cleaner,
}

impl Job {
    /// What it is called after its name.
    pub(crate) fn occupation(self) -> Occupation {
        match self {
            Self::Cook => Occupation::Cook,
            Self::Barkeep => Occupation::Barkeep,
            Self::Waiter => Occupation::Waiter,
            Self::Cleaner => Occupation::Cleaner,
        }
    }
}

/// Where a patron is going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Aim {
    /// To a seat (an index into `shared::inn::seats`), or sitting on it.
    Seat(usize),
    /// Out of the entrance door, gone once on it.
    Out,
    /// Up the stairs, gone for a while once on them.
    Upstairs,
}

impl InnRole {
    /// A patron going to seat `seat`.
    pub(crate) fn to_seat(seat: usize) -> Self {
        Self::Patron {
            aim: Aim::Seat(seat),
            seated: false,
        }
    }

    /// The seat it has or is going to.
    pub(crate) fn seat(self) -> Option<usize> {
        match self {
            Self::Patron {
                aim: Aim::Seat(seat),
                ..
            } => Some(seat),
            _ => None,
        }
    }

    /// Whether it is a patron.
    pub(crate) fn is_patron(self) -> bool {
        matches!(self, Self::Patron { .. })
    }

    /// The seat it sits on.
    pub(crate) fn seated_on(self) -> Option<usize> {
        match self {
            Self::Patron { seated: true, .. } => self.seat(),
            _ => None,
        }
    }
}
