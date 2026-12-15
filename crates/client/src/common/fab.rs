//! The menu of choices (`fab_menu`): what it is about, by categories, the
//! items feature modules offer for them, and what was picked. Each module
//! owns its own actions: for a category it serves it offers `FabItem`s while
//! the menu is open (`FabSystems::Answer`) and acts on `FabChosen` through
//! its usual path. See `docs/context/client/fab_menu.md`.

mod item;
mod menu;

use bevy::prelude::*;
use shared::id::Id;
use shared::spot::Spot;

pub use item::{FabIcon, FabItem, FabState, fab_slot};
pub use menu::{FabChosen, FabMenu, FabOpen, FabOpened, FabSystems};

/// What a target is, by what it offers. A target has a set of them, and its
/// items are what each one brings (`FabCategories`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FabCategory {
    /// Has a name: Examine.
    Named,
    /// Ground that can be walked to: Walk here, Mark ▸ and later more.
    Walkable,
    /// A creature seen: Cast ▸ with the bar's spells for a friend or an enemy
    /// (`abilities`).
    Creature,
    /// A creature that can be fought (every mob; no fighting players yet):
    /// Attack, Ranged Attack (`abilities`). Set by `entities`.
    Hostile,
    /// Another player's character: Tell (`chat`), Group ▸ (`group`). Set by
    /// `entities`.
    Player,
    /// Someone to talk to (The Way Inn's folk): Talk (`talk`). Set by
    /// `entities`.
    Talks,
    /// Someone who trades (players, NPCs the server would trade with): Trade
    /// (`trade`, which sets it by its own rule).
    Trades,
    /// A body: Butcher, Open (`butcher`, which sets it).
    Corpse,
}

impl FabCategory {
    const fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// A set of `FabCategory`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FabCategories(u32);

impl FabCategories {
    pub fn has(self, category: FabCategory) -> bool {
        self.0 & category.bit() != 0
    }

    pub fn add(&mut self, category: FabCategory) {
        self.0 |= category.bit();
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// What a thing at the point is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FabThing {
    /// The ground (on a level, the cell there: `FabTarget::cell`).
    Ground,
    /// A creature seen (`common::Other`), by id.
    Creature(Id),
    /// Any other token under the pointer (a corpse, say).
    Token(Entity),
    /// A bag (or cask, logs) on the ground, by its place.
    Bag(Spot),
    /// A place on the level's map: a door, stairs, a bench, a plant.
    Place,
    /// A sun or moon by the minimap.
    Sky,
}

/// One thing at the point the menu opened at.
#[derive(Clone, Debug, PartialEq)]
pub struct FabTarget {
    pub thing: FabThing,
    /// Its name, for the centre of the menu and Examine.
    pub name: String,
    pub categories: FabCategories,
    /// Where the menu opened, in window logical pixels.
    pub at: Vec2,
    /// The cell on the level there, if any (`dungeon_map` finds it).
    pub cell: Option<(i64, i64)>,
}

impl FabTarget {
    pub fn new(thing: FabThing, name: impl Into<String>, at: Vec2) -> Self {
        Self {
            thing,
            name: name.into(),
            categories: FabCategories::default(),
            at,
            cell: None,
        }
    }

    pub fn has(&self, category: FabCategory) -> bool {
        self.categories.has(category)
    }
}

/// The menu's resources and messages.
pub(super) fn register(app: &mut App) {
    app.init_resource::<FabMenu>()
        .add_message::<FabChosen>()
        .add_message::<FabOpened>();
}

#[cfg(test)]
mod tests;
