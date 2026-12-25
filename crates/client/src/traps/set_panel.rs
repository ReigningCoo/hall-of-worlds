//! Set Trap's panel: a requester choosing a carried trap or trigger item
//! and, optionally, one of the player's own traps on this level it is set
//! off after (linking it into a sequence); Choose Place then has the player
//! click or tap where to set it (`choosing.rs`).

use bevy::prelude::*;
use shared::id::Id;
use shared::trap::CarriedTrap;

mod answer;
mod markup;
mod show;

pub(super) use answer::answer_panel;
pub(super) use show::show_panel;

/// Whether the panel is up, and what its dropdowns offer, in their order.
#[derive(Resource, Default)]
pub(super) struct SetPanel {
    pub(super) open: bool,
    choices: Vec<CarriedTrap>,
    chosen: usize,
    /// Own traps it could follow, after "Nothing" at 0.
    afters: Vec<Id>,
    after: usize,
    /// Where to set it, chosen already (the menu of choices' Set Trap here):
    /// Choose Place sets it there.
    pub(super) here: Option<(i64, i64)>,
    /// The own trap to follow, chosen already (the menu of choices' Link).
    pub(super) link: Option<Id>,
}

impl SetPanel {
    /// Set Trap used: opens it with nothing chosen on the map before, or
    /// closes it.
    pub(super) fn toggle(&mut self) {
        let open = !self.open;
        self.close();
        self.open = open;
    }

    /// Closes it, forgetting what the menu of choices chose.
    fn close(&mut self) {
        self.open = false;
        self.here = None;
        self.link = None;
    }
}

pub(super) fn spawn_panel(mut commands: Commands) {
    commands.spawn(crate::dom::document(&markup::SET_TRAP));
}

#[cfg(test)]
mod tests;
