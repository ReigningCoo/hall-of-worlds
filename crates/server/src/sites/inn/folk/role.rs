//! What one of the inn's folk is, kept on its mob (`Mob::inn`).

/// One of the inn's folk: for now only patrons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InnRole {
    Patron {
        /// Where it is going, or sitting.
        aim: Aim,
        /// It has got there and sits (stands) facing its table.
        seated: bool,
    },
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
            Self::Patron { .. } => None,
        }
    }

    /// The seat it sits on.
    pub(crate) fn seated_on(self) -> Option<usize> {
        match self {
            Self::Patron { seated: true, .. } => self.seat(),
            Self::Patron { .. } => None,
        }
    }
}
