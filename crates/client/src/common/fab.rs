//! The menu of choices (`fab_menu`): what it is about, by categories, the
//! items feature modules offer for them, and what was picked. Each module
//! owns its own actions: for a category it serves it offers `FabItem`s while
//! the menu is open (`FabSystems::Answer`) and acts on `FabChosen` through
//! its usual path. See `docs/context/client/fab_menu.md`.

mod item;
mod item_spot;
mod menu;
mod part;

pub use part::FabPart;

use bevy::prelude::*;
use shared::id::Id;
use shared::spot::Spot;

pub use item::{FabIcon, FabItem, FabState, fab_slot};
pub use item_spot::{ExamineItem, FabItemPlace, FabItemSpot, WritingItemPointed};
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
    /// Anything a trap can be on (walkable ground, doors, chests): Search
    /// (`abilities`), Disarm Trap on a known trap (`traps`). Set by
    /// `dungeon_map`, and by `traps` where a trap is known.
    Trappable,
    /// A door in a wall: Open or Close (`player`). Set by `dungeon_map`.
    Openable,
    /// Something holding things (bags, chests): Open (`ground`,
    /// `crafting_bench`). Set by `dungeon_map` and `ground`.
    Container,
    /// A way elsewhere (stairs, the Hall's gates, a way into the inn): Go
    /// up, down or through (`dungeon_map`).
    Way,
    /// A plant, patch or fruit tree to pick from: Pick (`dungeon_map`).
    Pickable,
    /// A tree that can be felled: Fell Tree (`abilities`).
    Tree,
    /// A bench or rack with places: Use (`crafting_bench`), Take back in the
    /// player's own Way Inn room (`place_furniture`).
    Bench,
    /// A campfire or fireplace: Feed (`abilities`), Cook (`cooking`).
    Fire,
    /// Water that can be collected: Collect Water (`abilities`).
    Water,
    /// A known trap's safety, or one of the player's own traps: Work, Link
    /// (`traps`, which sets it).
    Safety,
    /// The world map's land: Travel here (`world_map`), Mark ▸ (`map_marks`).
    /// Set by `world_map`.
    Land,
    /// A world map poi or World Gate: Travel (`world_map`), Enter (`site`),
    /// Mark ▸ (`map_marks`). Set by `world_map`.
    Portal,
    /// One of the player's own map marks on the world map: Remove Mark
    /// (`map_marks`), Travel here (`world_map`). Set by `world_map`.
    OwnMark,
    /// One of the player's own companions (companions plan PR 4): Stance ▸,
    /// Companions (`companions`). Set by `entities`, which leaves it and any
    /// group mate's companion out of `Hostile`.
    OwnCompanion,
    /// An item wherever it is drawn (FAB menu on items PR 1): Examine
    /// (`fab_menu`). Set by `fab_menu`, with nothing else at the point.
    Item,
    /// An item carried or worn: Quick move (`inventory`), Repair (`repair`).
    OwnItem,
    /// An item lying in reach (the ground section): Quick move, Repair.
    GroundItem,
}

/// Every category, in order.
const ALL: [FabCategory; 25] = [
    FabCategory::Named,
    FabCategory::Walkable,
    FabCategory::Creature,
    FabCategory::Hostile,
    FabCategory::Player,
    FabCategory::Talks,
    FabCategory::Trades,
    FabCategory::Corpse,
    FabCategory::Trappable,
    FabCategory::Openable,
    FabCategory::Container,
    FabCategory::Way,
    FabCategory::Pickable,
    FabCategory::Tree,
    FabCategory::Bench,
    FabCategory::Fire,
    FabCategory::Water,
    FabCategory::Safety,
    FabCategory::Land,
    FabCategory::Portal,
    FabCategory::OwnMark,
    FabCategory::OwnCompanion,
    FabCategory::Item,
    FabCategory::OwnItem,
    FabCategory::GroundItem,
];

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

    /// Every category in the set.
    pub fn iter(self) -> impl Iterator<Item = FabCategory> {
        ALL.into_iter().filter(move |&category| self.has(category))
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
    /// An item drawn in the interface, by its id (`FabTarget::item`).
    Item(Id),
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
    /// The cell on the level there, if any (`dungeon_map` finds it): for a
    /// place, the cell of the thing itself (a door's, a plant's). On the world
    /// map, the point there (`world_map` finds it): the land's, a poi's or a
    /// mark's own.
    pub cell: Option<(i64, i64)>,
    /// What a place on the level is, for its owners (`dungeon_map` finds it).
    pub part: FabPart,
    /// An item's place and the client's copy of it (`FabThing::Item`): the
    /// copy is `inventory`'s to fill in for what is carried (`FabSystems::Find`).
    pub item: Option<(FabItemPlace, Option<Box<shared::item::Item>>)>,
}

impl FabTarget {
    pub fn new(thing: FabThing, name: impl Into<String>, at: Vec2) -> Self {
        Self {
            thing,
            name: name.into(),
            categories: FabCategories::default(),
            at,
            cell: None,
            part: FabPart::None,
            item: None,
        }
    }

    /// The item it is about, if it is one and its copy is known.
    pub fn item(&self) -> Option<&shared::item::Item> {
        self.item.as_ref()?.1.as_deref()
    }

    /// Where the item it is about is drawn, if it is one.
    pub fn item_place(&self) -> Option<FabItemPlace> {
        self.item.as_ref().map(|(place, _)| *place)
    }

    pub fn has(&self, category: FabCategory) -> bool {
        self.categories.has(category)
    }
}

/// The menu's resources and messages.
pub(super) fn register(app: &mut App) {
    app.init_resource::<FabMenu>()
        .add_message::<FabChosen>()
        .add_message::<FabOpened>()
        .add_message::<ExamineItem>()
        .init_resource::<WritingItemPointed>();
}

#[cfg(test)]
mod tests;
