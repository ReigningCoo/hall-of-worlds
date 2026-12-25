//! `BottleForm`: what one bottle is, empty or holding a liquid, and how it looks.

use serde::{Deserialize, Serialize};

use super::{Contents, Liquid};
use crate::ferment::GlassTime;
use crate::item::{Item, Quality};
use crate::item_form::ItemForm;
use crate::material::{Category, Material};
use crate::ware::Finish;

/// What an empty bottle weighs, in grams: small, thick glass and a stopper.
pub const EMPTY_GRAMS: u32 = 120;
/// What a full one weighs, in grams, whatever it holds: about 100 ml more.
pub const POTION_GRAMS: u32 = 220;

/// A bottle (`ItemKind::Bottle`): what it holds and a seed for how it looks.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct BottleForm {
    /// What is in it, none when empty; the liquid's look comes from this alone.
    pub liquid: Option<Liquid>,
    /// A seed the client picks the bottle's shape, glass and stopper from. A
    /// stack shows its bottom one's; stacks don't compare it.
    pub look: u64,
    /// Stoppered since it was filled from a cask (drinks decision 15): never
    /// spoils until opened. Saves from before this (2026-11-18) load unsealed.
    pub sealed: bool,
    /// A sealed drink's time ageing in it (`ferment::GlassTime`).
    pub glass: GlassTime,
    /// What it is made of when not glass (glass and pottery plan PR 1): none
    /// for glass and older saves.
    pub material: Option<Material>,
    /// Its glass's colour, when blown from coloured glass (glass and pottery
    /// plan PR 5). None in older saves.
    pub finish: Option<Finish>,
    /// How good the bottle itself is, apart from what is in it (owner,
    /// 2026-12-24): what it is worth, and what an emptied one is again.
    /// Older saves' are Common.
    pub quality: Quality,
}

/// What bottles usually are: glass.
pub const BOTTLE_MATERIAL: Material = Material::Glass;

impl BottleForm {
    /// One holding this, or empty; a potion with no doses is an empty bottle.
    pub fn new(liquid: Option<Liquid>, look: u64) -> Self {
        let liquid = liquid.filter(|liquid| liquid.contents().is_none_or(|it| !it.is_empty()));
        Self {
            liquid,
            look,
            sealed: false,
            glass: GlassTime::default(),
            material: None,
            finish: None,
            quality: Quality::Common,
        }
    }

    /// This bottle holding `liquid` (or emptied) instead, unsealed, its look,
    /// material and own quality kept.
    pub fn refilled(&self, liquid: Option<Liquid>) -> Self {
        Self {
            material: self.material,
            finish: self.finish,
            quality: self.quality,
            ..Self::new(liquid, self.look)
        }
    }

    /// The same made of `material`, kept only if it isn't glass.
    pub fn made_of(self, material: Material) -> Self {
        Self {
            material: (material != BOTTLE_MATERIAL).then_some(material),
            ..self
        }
    }

    /// A new one as rolled at `quality`: an empty one's is its own; a full
    /// one's is what is in it, in a Common bottle.
    pub fn rolled_at(self, quality: Quality) -> Self {
        match self.is_empty() {
            true => Self { quality, ..self },
            false => self,
        }
    }

    /// What it is made of: glass unless it says.
    pub fn material(&self) -> Material {
        self.material.unwrap_or(BOTTLE_MATERIAL)
    }

    /// Whether a bottle may be made of `material`: glass or fired clay.
    pub fn takes(material: Material) -> bool {
        matches!(material.category(), Category::Glass | Category::Ceramic)
    }

    /// The same, sealed if it holds something; unsealed if not.
    pub fn with_seal(self, sealed: bool) -> Self {
        Self {
            sealed: sealed && self.liquid.is_some(),
            ..self
        }
    }

    /// Whether nothing is in it.
    pub fn is_empty(&self) -> bool {
        self.liquid.is_none()
    }

    /// A potion's contents: empty for anything else.
    pub fn contents(&self) -> &Contents {
        const EMPTY: &Contents = &Contents::EMPTY;
        self.liquid
            .as_ref()
            .and_then(Liquid::contents)
            .unwrap_or(EMPTY)
    }

    /// Whether it holds a potion.
    pub fn is_potion(&self) -> bool {
        matches!(self.liquid, Some(Liquid::Potion(_)))
    }

    /// "Empty Bottle", "Potion", or "Bottle of" its liquid ("Bottle of Moon
    /// Water"); not of glass, its material too ("Empty Stoneware Bottle").
    pub fn name(&self) -> String {
        let bottle = match self.material {
            Some(material) => format!("{} Bottle", material.name()),
            None => "Bottle".to_owned(),
        };
        match &self.liquid {
            None => format!("Empty {bottle}"),
            Some(Liquid::Potion(_)) => "Potion".to_owned(),
            Some(liquid) => format!("{bottle} of {}", liquid.name()),
        }
    }

    /// What one weighs.
    pub fn grams(&self) -> u32 {
        match self.is_empty() {
            true => EMPTY_GRAMS,
            false => POTION_GRAMS,
        }
    }
}

impl<'de> Deserialize<'de> for BottleForm {
    /// Messages (postcard) carry exactly what is written; saves (RON) may be
    /// from before liquids (2026-11-17), with only `contents`: a potion, or an
    /// empty bottle when it had none.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        if !deserializer.is_human_readable() {
            let wire = Wire::deserialize(deserializer)?;
            let bottle = Self::new(wire.liquid, wire.look).with_seal(wire.sealed);
            return Ok(Self {
                glass: wire.glass,
                material: wire.material,
                finish: wire.finish,
                quality: wire.quality,
                ..bottle
            });
        }
        let saved = Saved::deserialize(deserializer)?;
        let liquid = saved.liquid.or(Some(Liquid::Potion(saved.contents)));
        let bottle = Self::new(liquid, saved.look).with_seal(saved.sealed);
        Ok(Self {
            glass: saved.glass,
            material: saved.material,
            finish: saved.finish,
            quality: saved.quality,
            ..bottle
        })
    }
}

/// A bottle as messages carry it.
#[derive(Deserialize)]
#[serde(rename = "BottleForm")]
struct Wire {
    liquid: Option<Liquid>,
    look: u64,
    sealed: bool,
    glass: GlassTime,
    material: Option<Material>,
    finish: Option<Finish>,
    quality: Quality,
}

/// A bottle as saved, now or before liquids.
#[derive(Deserialize)]
#[serde(rename = "BottleForm")]
struct Saved {
    #[serde(default)]
    liquid: Option<Liquid>,
    #[serde(default)]
    contents: Contents,
    look: u64,
    #[serde(default)]
    sealed: bool,
    #[serde(default)]
    glass: GlassTime,
    #[serde(default)]
    material: Option<Material>,
    #[serde(default)]
    finish: Option<Finish>,
    #[serde(default)]
    quality: Quality,
}

impl Item {
    /// Its bottle made to hold `liquid` instead (or emptied), its look,
    /// material and own quality kept; a new glass one if it isn't a bottle.
    /// `Item::quality` is then the bottle's own when empty, else none: what
    /// made the liquid says how good that is. Fresh again, as only what is in
    /// a bottle decays.
    pub fn refill_bottle(&mut self, liquid: Option<Liquid>) {
        let bottle = match self.bottle() {
            Some(bottle) => bottle.refilled(liquid),
            None => BottleForm::new(liquid, 0),
        };
        self.quality = bottle.is_empty().then_some(bottle.quality);
        self.inn.drink &= !bottle.is_empty();
        self.condition = Default::default();
        self.decay = Default::default();
        self.form = Some(ItemForm::Bottle(bottle));
    }

    /// Bottles joined by `part`'s: the drink in them counts as open as long
    /// as the longest open of the two (`GlassTime::opened_for`).
    pub(crate) fn keep_older_glass(&mut self, part: &Item) {
        let theirs = part.bottle().map_or(0, |bottle| bottle.glass.opened_for);
        if let Some(ItemForm::Bottle(bottle)) = &mut self.form {
            bottle.glass.opened_for = bottle.glass.opened_for.max(theirs);
        }
    }

    /// Its bottle, if it is one.
    pub fn bottle(&self) -> Option<&BottleForm> {
        match &self.form {
            Some(ItemForm::Bottle(bottle)) => Some(bottle),
            _ => None,
        }
    }
}
