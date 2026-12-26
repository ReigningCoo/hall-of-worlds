//! How many cells each look is drawn to fill.

use super::Look;

impl Look {
    /// The cells it is drawn to fill, wide and long: only the proportions matter.
    pub fn cells(&self) -> (u8, u8) {
        match self {
            Self::Gem { .. } | Self::Ring { .. } | Self::Necklace { .. } => (1, 1),
            Self::Parcel => (2, 2),
            Self::Keepsake
            | Self::Herb(_)
            | Self::Key(_)
            | Self::Bottle { .. }
            | Self::Ointment(_)
            | Self::Paste(_)
            | Self::Powder(_)
            | Self::Flour(_)
            | Self::Egg(_)
            | Self::Yeast
            | Self::Recipe(_)
            | Self::SpellScroll
            | Self::Solid(_)
            | Self::Spoiled(_)
            | Self::Dyestuff(_)
            | Self::Colourant(_)
            | Self::Glaze(_)
            | Self::Coin(_) => (1, 1),
            Self::Backpack => (3, 4),
            Self::Bag => (3, 3),
            Self::Pouch => (2, 2),
            Self::Keyring | Self::HerbPouch => (2, 1),
            Self::Tack(tack) => {
                let shape = tack.tack.kind().def().shape;
                (shape.width, shape.height)
            }
            Self::Food(_) => (2, 1),
            Self::Butchered(part) => part.cells,
            Self::Dish(dish) => dish.cells,
            Self::Stock(stock) => stock.cells,
            Self::Tool(kind) | Self::Ware(kind, _) => super::super::tool::cells(*kind),
            Self::Cask(cask) => super::super::cask::cells(*cask),
            Self::Furniture(form) => super::super::furniture::cells(form),
            Self::Part(part) => part.cells,
            Self::Lace(_) => (1, 1),
            Self::Trap(trap) => trap.piece.cells(),
            Self::Sheath(sheath) => sheath.cells,
            Self::Blank(blank) => blank.cells,
            Self::JewelBlank(blank) => blank.cells,
            Self::Log(_) => (8, 3),
            Self::Kindling(_) => (2, 1),
            Self::Vessel(vessel, _) => super::super::vessel::cells(*vessel),
            Self::Fruit(fruit) => fruit.cells,
            Self::Vegetable(vegetable) => vegetable.cells,
            Self::Fungus(fungus) => fungus.cells,
            Self::Blade { blade, .. } => blade.cells,
            Self::Blunt { blunt, .. } => blunt.cells,
            Self::Shield { shield, .. } => shield.cells,
            Self::Ranged { ranged, .. } => ranged.cells,
            Self::Ammo(ammo) => ammo.cells,
            Self::Gear(kind) => super::super::ranged::gear_cells(*kind),
            Self::Hands { hands, .. } => hands.cells,
            Self::Shoulders { shoulders, .. } => shoulders.cells,
            Self::Torso { torso, .. } => torso.cells,
            Self::Head { head, .. } => head.cells,
            Self::Arms { arms, .. } => arms.cells,
            Self::Legs { legs, .. } => legs.cells,
            Self::Waist { waist, .. } => waist.cells,
            Self::Feet { feet, .. } => feet.cells,
            Self::Neck { neck, .. } => neck.cells,
            Self::Footwear { footwear, .. } => footwear.cells,
            Self::Under { under, .. } => under.cells,
            Self::Clothing { clothing, .. } => clothing.cells,
            Self::Set { set, .. } => set.cells,
            Self::Body { layout, .. } => super::super::body::cells(layout),
            Self::Character { .. } | Self::Morph(_) => super::super::character::CELLS,
            Self::Portrait(_) => super::super::character::PORTRAIT_CELLS,
            // As the weapon itself, if ever drawn alone.
            Self::Sheathed(weapon) => weapon.cells(),
        }
    }
}
