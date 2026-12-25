//! `Item`: one item, with its id, kind and what is inside it.

use serde::{Deserialize, Serialize};

use crate::armour::set::SetKind;
use crate::creature::{Location, Size};
use crate::id::Id;
use crate::item::{Favour, ItemKind, Known, Made, OfInn, Placed, Quality, Saved, Shape};
use crate::item_form::ItemForm;
use crate::item_set::SetPiece;
use crate::quest::QuestId;
use crate::world::WorldId;

/// When and where an item was made. Each world has its own clock, so a minute
/// means nothing without its world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MadeAt {
    pub world: WorldId,
    /// Game minutes on that world's clock.
    pub minute: u64,
}

/// One item: it keeps its id for good, wherever it goes. Read through `Saved`,
/// which folds an old save's stacked coins into a count.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Saved")]
pub struct Item {
    pub id: Id,
    pub kind: ItemKind,
    /// What is in its grid, if it has one.
    pub contents: Vec<Placed>,
    pub made: Made,
    /// How good it is: it can change later, and it is still the same item. `None`
    /// for kinds without quality.
    #[serde(default)]
    pub quality: Option<Quality>,
    /// Where and when it was made, when that is known.
    #[serde(default)]
    pub made_at: Option<MadeAt>,
    /// Its own name, if it has one: every artifact does.
    #[serde(default)]
    pub name: Option<String>,
    /// The set it is a piece of, if any (`shared::item_set`).
    #[serde(default)]
    pub set: Option<SetPiece>,
    /// What it is physically like, for kinds rolled that way.
    #[serde(default)]
    pub form: Option<ItemForm>,
    /// Blessed, cursed or neither.
    #[serde(default)]
    pub favour: Option<Favour>,
    /// Which of its secrets have been found out.
    #[serde(default)]
    pub known: Known,
    /// The items stacked on this one, the top last: see `stack`. Each of them has
    /// nothing above it. Always empty for a counted kind, which has `count`.
    #[serde(default)]
    pub above: Vec<Item>,
    /// How many it is, for a counted kind (`ItemDef::counted`): a stack of coins is
    /// one item with a count. Always 1 for any other kind. `count()` is how many a
    /// whole stack holds, of either sort.
    #[serde(default = "one")]
    pub count: u32,
    /// The quest it belongs to, for a quest item (owner): worth nothing else,
    /// never bought, given or traded, destroyed if dropped, and gone if the
    /// quest fails or is given up. Each character's own.
    #[serde(default)]
    pub quest: Option<QuestId>,
    /// A poison spread on it (`shared::coating`), for the hits it has left.
    #[serde(default)]
    pub coating: Option<crate::coating::Coating>,
    /// What a potion it was quenched in left on it (`shared::craft`).
    #[serde(default)]
    pub quenched: Option<crate::craft::Quenched>,
    /// The pattern of the pattern-welded ingot it was smithed from
    /// (`shared::smithing`, PR 7): its blows' strength.
    #[serde(default)]
    pub pattern: Option<crate::smithing::Pattern>,
    /// How good it is now, and the most repair brings back (`shared::
    /// durability`); perfect for anything saved before.
    #[serde(default)]
    pub condition: crate::durability::Condition,
    /// Its decay clock (`shared::durability`, PR 2): what is left towards
    /// its next hundredth, since when it lies on the ground, salted.
    #[serde(default)]
    pub decay: crate::durability::Decay,
    /// Locked by its owner (companions' home plan PR 2): a player's own
    /// can't be traded, a companion's is never swapped out by itself.
    #[serde(default)]
    pub locked: bool,
    /// What of it is The Way Inn's, gone when its holder leaves, and its
    /// deposit if bought at the bar (`of_inn.rs`): nothing in older saves.
    #[serde(default)]
    pub inn: OfInn,
}

/// What `count` is when a save doesn't say.
pub(super) fn one() -> u32 {
    1
}

impl Item {
    pub fn new(id: Id, kind: ItemKind) -> Self {
        Self {
            id,
            kind,
            contents: Vec::new(),
            made: Made::for_body(kind, Size::Medium, Some(10), false),
            quality: None,
            made_at: None,
            name: None,
            set: None,
            form: None,
            favour: None,
            known: Known::default(),
            above: Vec::new(),
            count: 1,
            quest: None,
            coating: None,
            quenched: None,
            pattern: None,
            condition: Default::default(),
            decay: Default::default(),
            locked: false,
            inn: OfInn::default(),
        }
    }

    /// What it is called: its own name, or by its form or kind, saying its size
    /// unless that is `Medium`, and whether it is blessed, cursed or magical. For a
    /// client, whose copy says only what is known of those: not for the server to
    /// send, as its own copy has them all.
    pub fn name(&self) -> String {
        let favour = self.favour.map(|favour| match favour {
            Favour::Blessed => "Blessed",
            Favour::Cursed => "Cursed",
        });
        let magical = self.is_magical().then_some("Magical");
        let states: Vec<&str> = favour.into_iter().chain(magical).collect();
        if let Some(name) = &self.name {
            return match states.is_empty() {
                true => name.clone(),
                false => format!("{name} ({})", states.join(", ")),
            };
        }
        let plain = self.plain_name();
        match states.is_empty() {
            true => plain,
            false => format!("{} {plain}", states.join(" ")),
        }
    }

    /// What it is called by its form or kind, with its size.
    fn plain_name(&self) -> String {
        let plain = match &self.form {
            // "Stoneware Bowl" (`shared::ware`).
            // Kept for a finish alone on its usual material: "Retort".
            Some(ItemForm::Ware(ware)) if Some(ware.material) == self.kind.usual_material() => {
                self.kind.def().name.to_owned()
            }
            Some(ItemForm::Ware(ware)) => {
                format!("{} {}", ware.material.name(), self.kind.def().name)
            }
            Some(ItemForm::Tack(_)) | None => self.kind.def().name.to_owned(),
            Some(form) => form.name(),
        };
        match self.made.size {
            Size::Medium => plain,
            size => format!("{} {plain}", size.name()),
        }
    }

    /// The cells it takes up, by its kind and the size it was made.
    pub fn shape(&self) -> Shape {
        let shape = self.form.as_ref().and_then(ItemForm::shape);
        let shape = shape.unwrap_or(self.kind.def().shape);
        shape.scaled(self.made.size)
    }

    /// What it weighs with everything in it and stacked on it, in grams: all of
    /// a counted one.
    pub fn total_weight(&self) -> u32 {
        let stacked: u32 = self.above.iter().map(Item::total_weight).sum();
        self.own_weight() * self.count + stacked
    }

    /// What one item of it weighs, with anything in it, but not what is stacked on
    /// it: one of a counted one.
    pub fn own_weight(&self) -> u32 {
        let set: u32 = self.set_gems().map(Item::total_weight).sum();
        let own = self
            .form
            .as_ref()
            .and_then(|form| form.grams_at(self.made.size));
        let own = own.unwrap_or(self.kind.def().weight);
        let mut inside = weight_of(&self.contents);
        if self
            .container()
            .is_some_and(|container| container.lighter_by_quality)
        {
            inside = self.quality.unwrap_or_default().lightened(inside);
        }
        own + inside + set
    }

    /// Where it also takes the Middle layer: its kind's padding, or torso armour that
    /// is lined or padding itself.
    pub fn padded(&self) -> &'static [Location] {
        match &self.form {
            Some(ItemForm::Torso(torso)) if torso.padded() => &[Location::Torso],
            Some(ItemForm::Arms(arms)) if arms.padded() => &[Location::Arms],
            // Other sets come with their padding anyway.
            Some(ItemForm::Set(set)) if set.kind == SetKind::Coat && set.padded() => {
                &[Location::Torso]
            }
            _ => self.kind.def().wear.map_or(&[], |wear| wear.padded),
        }
    }

    /// Where its kind is worn that its form leaves bare: a sleeveless shirt's arms,
    /// the feet of footless and stirrup hose.
    pub fn bare(&self) -> &'static [Location] {
        match &self.form {
            Some(ItemForm::Under(under)) => under.garment.bare(),
            Some(ItemForm::Clothing(clothing)) => clothing.garment.bare(),
            _ => &[],
        }
    }

    /// Where it is worn: its kind's locations, less any its form leaves bare;
    /// a shield slung on the back, the back (`worn_at.rs`).
    pub fn worn_locations(&self) -> Vec<Location> {
        if self.is_slung() {
            return vec![Location::Back];
        }
        let bare = self.bare();
        self.kind.def().wear.map_or(Vec::new(), |wear| {
            wear.locations
                .iter()
                .copied()
                .filter(|location| !bare.contains(location))
                .collect()
        })
    }

    /// The gems set in it.
    pub fn set_gems(&self) -> impl Iterator<Item = &Item> {
        self.form.iter().flat_map(ItemForm::gems)
    }

    /// How many grids deep it is, itself and what could be in it now: 0 if it
    /// has no grid.
    pub(super) fn grids_deep(&self) -> u32 {
        if self.container().is_none() {
            return 0;
        }
        let inside = self.contents.iter().map(|placed| placed.item.grids_deep());
        1 + inside.max().unwrap_or(0)
    }

    /// Whether `id` is this item, somewhere inside it or stacked on it.
    pub(super) fn holds_or_is(&self, id: Id) -> bool {
        self.id == id
            || self.has_above(id)
            || self
                .contents
                .iter()
                .any(|placed| placed.item.holds_or_is(id))
            || self.set_gems().any(|gem| gem.holds_or_is(id))
    }
}

pub(super) fn weight_of(placed: &[Placed]) -> u32 {
    placed.iter().map(|placed| placed.item.total_weight()).sum()
}
