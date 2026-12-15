//! Swimmers on the server (Bestiary plan PR 19, `shared::swim`): a fish's
//! mover keeps it in the water (`Mob::mover`, `mob::kind_footing`), and its
//! body for reaching (`combat::Body::swimming`) lets blows pass between it
//! and only those standing in the water too.

use shared::clearance::Footing;
use shared::combat::Body;
use shared::relief::Relief;

use super::super::Mob;
use super::Spot;

impl Mob {
    /// Whether it keeps to the water (`Footing::Aquatic`).
    pub(crate) fn swims(&self) -> bool {
        self.mover().1 == Footing::Aquatic
    }

    /// Its body where it stands, for reaching: its size, how high it flies
    /// and whether it swims.
    pub(crate) fn body(&self, relief: Option<&Relief>) -> Body {
        Body::on(relief, self.spot, self.size())
            .flying(self.flight())
            .swimming(self.swims())
    }
}

impl Spot {
    /// Its body for reaching: its kind's size, how high it flies and
    /// whether it swims (`swim::swims`: a player never does).
    pub(in super::super) fn body(&self, relief: Option<&Relief>) -> Body {
        Body::on(relief, self.at, self.kind.def().size)
            .flying(self.flight)
            .swimming(shared::swim::swims(self.kind))
    }
}

#[cfg(test)]
mod tests;
