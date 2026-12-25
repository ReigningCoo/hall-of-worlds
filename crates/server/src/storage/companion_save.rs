//! What is saved of a character's companion (companions plan PR 2): its
//! record (`shared::companion::Companion`), how its body is rolled, and
//! whether it lies knocked out or is kept at The Way Inn, its gear and a
//! hireling's skill sheet. The same on every
//! world: it goes wherever its owner goes.

use serde::{Deserialize, Serialize};
use shared::companion::Companion;
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::rng::Seed;
use shared::sheet::Appearance;

/// A companion as saved with its owner's character.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanionSave {
    pub companion: Companion,
    /// Its kind of creature.
    pub creature: CreatureKind,
    pub gender: Gender,
    /// What its body is rolled from (`entities::spawn_as`): the same body
    /// each time it is made.
    pub seed: Seed,
    /// Knocked out: it is made again lying down, with no Health.
    #[serde(default)]
    pub out: bool,
    /// Kept at The Way Inn, in a bed or basket of their own rooms, rather
    /// than with them (companions plan PR 5).
    #[serde(default)]
    pub at_inn: bool,
    /// Waiting in their own rooms at The Way Inn while their owner is in the
    /// Hall or the inn (companions' home plan PR 1): with them still, but on
    /// no level beside them, and needing no bed; they rejoin them once they
    /// step out onto a planet (`companions::waiting`).
    #[serde(default)]
    pub waiting: bool,
    /// Its own looks, where they aren't what its seed rolls: a wild animal
    /// tamed (companions plan PR 8) keeps the looks it had.
    #[serde(default)]
    pub looks: Option<Appearance>,
    /// A hireling's quality (companions plan PR 10), raising every attribute
    /// of its body (`shared::companion::board::with_quality`); Common for the
    /// rest and older saves.
    #[serde(default)]
    pub quality: shared::item::Quality,
    /// What it wears and carries, once made (companions plan PR 13): its own
    /// from then on, with what it was given and less what was taken back;
    /// `None` until first made, then rolled from its seed.
    #[serde(default)]
    pub gear: Option<shared::item::Inventory>,
    /// A hireling's own skill sheet (companions' home plan PR 4): rolled
    /// the first time it is made (`shared::companion::skills`), then
    /// practised by doing. `None` until then, and always for pets and
    /// escortees.
    #[serde(default)]
    pub skills: Option<shared::skill::Skills>,
    /// A hireling's own spellbook (companions' home plan PR 5): written the
    /// first time it is made from the spells its job and id roll
    /// (`shared::grimoire::book_of`), then its own; cast from by its sheet.
    /// `None` until then, and always for pets and escortees.
    #[serde(default)]
    pub spellbook: Option<shared::spell::Spellbook>,
    /// A hireling's own recipe book (companions' home plan PR 7): scrolls
    /// its owner gave it, read in (`companions::given`). Empty for the rest.
    #[serde(default)]
    pub recipes: shared::recipe::RecipeBook,
    /// A pet's stage of life, the furthest it has reached: it grows up and
    /// then stays grown (owner). `None` until first kept, and for the rest.
    #[serde(default)]
    pub stage: Option<shared::livestock::Stage>,
}
