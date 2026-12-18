//! The gems set in an item: a ring's or necklace's settings'.

use super::ItemForm;
use crate::item::Item;

impl ItemForm {
    /// The gems set in it.
    pub fn gems(&self) -> impl Iterator<Item = &Item> {
        let settings = match self {
            Self::Ring(ring) => ring.settings.as_slice(),
            Self::Necklace(necklace) => necklace.settings.as_slice(),
            Self::Gem(_)
            | Self::Blade(_)
            | Self::Blunt(_)
            | Self::Ranged(_)
            | Self::Shield(_)
            | Self::Ammo(_)
            | Self::Hands(_)
            | Self::Shoulders(_)
            | Self::Torso(_)
            | Self::Head(_)
            | Self::Arms(_)
            | Self::Legs(_)
            | Self::Waist(_)
            | Self::Feet(_)
            | Self::Neck(_)
            | Self::Footwear(_)
            | Self::Under(_)
            | Self::Clothing(_)
            | Self::Set(_)
            | Self::Key(_)
            | Self::Herb(_)
            | Self::Bottle(_)
            | Self::Fruit(_)
            | Self::Vegetable(_)
            | Self::Fungus(_)
            | Self::Ointment(_)
            | Self::Paste(_)
            | Self::Powder(_)
            | Self::Cask(_)
            | Self::Flour(_)
            | Self::Egg(_)
            | Self::Log(_)
            | Self::Kindling(_)
            | Self::Vessel(_)
            | Self::Yeast(_)
            | Self::Food(_)
            | Self::Recipe(_)
            | Self::SpellScroll(_)
            | Self::Tack(_)
            | Self::Lantern(_)
            | Self::Butchered(_)
            | Self::Stock(_)
            | Self::Work(_)
            | Self::Furniture(_)
            | Self::Part(_)
            | Self::Trap(_)
            | Self::Sheath(_)
            | Self::Lace(_)
            | Self::Dyestuff(_)
            | Self::Colourant(_)
            | Self::Glaze(_)
            | Self::Ware(_)
            | Self::Spoiled(_)
            | Self::Pet(_) => &[],
        };
        settings.iter().filter_map(|setting| setting.gem.as_ref())
    }
}
