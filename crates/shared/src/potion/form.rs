//! `BottleForm`: what one bottle is, empty or holding a liquid, and how it looks.

use serde::{Deserialize, Serialize};

use super::{Contents, Liquid};
use crate::ferment::GlassTime;
use crate::item::Item;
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
        }
    }

    /// This bottle holding `liquid` (or emptied) instead, unsealed, its look
    /// and material kept.
    pub fn refilled(&self, liquid: Option<Liquid>) -> Self {
        Self {
            material: self.material,
            finish: self.finish,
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
}

impl Item {
    /// Its bottle holding `liquid` instead (or emptied), its look and
    /// material kept; a new glass one if it isn't a bottle.
    pub fn bottle_refilled(&self, liquid: Option<Liquid>) -> BottleForm {
        match self.bottle() {
            Some(bottle) => bottle.refilled(liquid),
            None => BottleForm::new(liquid, 0),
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
