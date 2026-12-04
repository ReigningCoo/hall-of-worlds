//! `ItemCategory`: the broad sorts of item, for filtering and sorting grids.

use serde::{Deserialize, Serialize};

use super::ItemKind;

/// A broad sort of item. Every kind is in exactly one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ItemCategory {
    Weapons,
    Armour,
    Clothing,
    Jewellery,
    Containers,
    Food,
    Valuables,
    Materials,
    Other,
}

impl ItemCategory {
    /// Every category, in the order they are listed.
    pub const ALL: [Self; 9] = [
        Self::Weapons,
        Self::Armour,
        Self::Clothing,
        Self::Jewellery,
        Self::Containers,
        Self::Food,
        Self::Valuables,
        Self::Materials,
        Self::Other,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Weapons => "Weapons",
            Self::Armour => "Armour",
            Self::Clothing => "Clothing",
            Self::Jewellery => "Jewellery",
            Self::Containers => "Containers",
            Self::Food => "Food",
            Self::Valuables => "Valuables",
            Self::Materials => "Materials",
            Self::Other => "Other",
        }
    }
}

impl ItemKind {
    /// Its category. Every kind is listed by hand, with no catch-all, so a new kind
    /// can't build until it has one.
    pub const fn category(self) -> ItemCategory {
        use ItemCategory::*;
        match self {
            Self::Axe
            | Self::Arrow
            | Self::CrossbowBolt
            | Self::SlingShot
            | Self::BlowgunDart
            | Self::ClayPellet
            | Self::SpearThrowerDart
            | Self::Boomerang
            | Self::Blowgun
            | Self::Bolas
            | Self::Bow
            | Self::Crossbow
            | Self::Lasso
            | Self::Sling
            | Self::SpearThrower
            | Self::ThrowingClub
            | Self::ThrowingDart
            | Self::ThrowingNet
            | Self::Club
            | Self::Mace
            | Self::Hammer
            | Self::Flail
            | Self::ChainWeapon
            | Self::Staff
            | Self::FightingStick
            | Self::Whip
            | Self::Knuckles
            | Self::Dagger
            | Self::Knife
            | Self::Longsword
            | Self::Polearm
            | Self::ShortSword
            | Self::Spear
            | Self::Sword => Weapons,
            Self::ArmArmour
            | Self::ArmingCap
            | Self::ArmingVest
            | Self::Barding
            | Self::BevoredHelm
            | Self::Chausses
            | Self::FootArmour
            | Self::Coif
            | Self::Collar
            | Self::Gorget
            | Self::Bevor
            | Self::Aventail
            | Self::Mantle
            | Self::DemiGauntlets
            | Self::FullArmour
            | Self::HalfArmour
            | Self::ArmourCoat
            | Self::Corslet
            | Self::Gambeson
            | Self::Gauntlets
            | Self::Helmet
            | Self::LegArmour
            | Self::PaddedChausses
            | Self::PaddedGloves
            | Self::ShoulderArmour
            | Self::TorsoArmour
            | Self::CuirassierTassets
            | Self::WaistArmour
            | Self::Shield => Armour,
            Self::Belt
            | Self::Boots
            | Self::Caparison
            | Self::Cloak
            | Self::FingerlessGloves
            | Self::Gloves
            | Self::Hat
            | Self::Shoes
            | Self::Sandals
            | Self::Clogs
            | Self::Slippers
            | Self::Socks
            | Self::Shirt
            | Self::Braies
            | Self::BreastBand
            | Self::Loincloth
            | Self::Hose
            | Self::Petticoat
            | Self::LinenCoif
            | Self::Wimple
            | Self::Surcoat
            | Self::TShirt
            | Self::Tabard
            | Self::Trousers
            | Self::Tunic
            | Self::Robe
            | Self::Doublet
            | Self::Bodice
            | Self::Vest
            | Self::Skirt
            | Self::Hood
            | Self::Cap
            | Self::Headcloth
            | Self::Headdress
            | Self::Neckwear
            | Self::Shawl => Clothing,
            Self::Necklace | Self::Ring => Jewellery,
            Self::Backpack
            | Self::Bag
            | Self::BagOfHolding
            | Self::HerbPouch
            | Self::Keyring
            | Self::Pouch
            | Self::Quiver
            | Self::BoltCase
            | Self::ShotPouch
            | Self::Sheath
            | Self::Scabbard
            | Self::Frog
            | Self::SmallBox => Containers,
            Self::Fruit
            | Self::Vegetable
            | Self::Fungus
            | Self::Bread
            | Self::DwarvenBread
            | Self::Egg
            | Self::Dish
            | Self::Intermediate
            | Self::RawMeat
            | Self::Meat => Food,
            Self::CopperCoin | Self::SilverCoin | Self::GoldCoin | Self::Gem => Valuables,
            Self::Stone
            | Self::Herb
            | Self::Flour
            | Self::Log
            | Self::Kindling
            | Self::Ash
            | Self::Tanbark
            | Self::Alum
            | Self::AlumStone
            | Self::Dyestuff
            | Self::Fibre
            | Self::Abrasive
            | Self::Glass
            | Self::Clay
            | Self::Sand
            | Self::Soda
            | Self::Lime
            | Self::Grog
            | Self::Colourant
            | Self::Glaze
            | Self::Ingot
            | Self::Leather
            | Self::Cloth
            | Self::Thread
            | Self::Plank
            | Self::WorkPiece
            | Self::Yeast
            | Self::Salt
            | Self::Sulphur
            | Self::Mercury
            | Self::AnimalPart
            | Self::Buckle
            | Self::Rivets
            | Self::WeaponHead
            | Self::Arrowheads
            | Self::BoltHeads
            | Self::CaskHoops
            | Self::CrossbowProd
            | Self::Fittings
            | Self::Strap
            | Self::LeatherCord => Materials,

            Self::Lantern
            | Self::BeltHook
            | Self::GoatsFoot
            | Self::Windlass
            | Self::Cranequin
            | Self::OilPress
            | Self::MortarAndPestle
            | Self::Retort
            | Self::Alembic
            | Self::Cupel
            | Self::Filter
            | Self::Pelican
            | Self::Cauldron
            | Self::Pan
            | Self::Bowl
            | Self::Sieve
            | Self::Saw
            | Self::Froe
            | Self::Drawknife
            | Self::Chisel
            | Self::RoundKnife
            | Self::Awl
            | Self::Last
            | Self::Stamps
            | Self::Cards
            | Self::Spindle
            | Self::BandLoom
            | Self::Vat
            | Self::Shears
            | Self::Needle
            | Self::JewellersHammer
            | Self::Pliers
            | Self::Blowpipe
            | Self::Graver
            | Self::Burnisher
            | Self::Anvil
            | Self::SmallAnvil
            | Self::SlackTub
            | Self::Grindstone
            | Self::Tongs
            | Self::SwageBlock
            | Self::Stakes
            | Self::DrawPlate
            | Self::MailPliers
            | Self::Files
            | Self::Vise
            | Self::SmithsCrucible
            | Self::Moulds
            | Self::Table
            | Self::Chair
            | Self::Bench
            | Self::Workbench
            | Self::AlchemyBench
            | Self::CaskRack
            | Self::BottleRack
            | Self::BarCounter
            | Self::Chest
            | Self::Wardrobe
            | Self::Bed
            | Self::GamesTable
            | Self::StandingBarrel
            | Self::Crates
            | Self::Candles
            | Self::Cask
            | Self::Tap
            | Self::Vessel
            | Self::Bottle
            | Self::Ointment
            | Self::Paste
            | Self::Powder
            | Self::Key
            | Self::Recipe
            | Self::Keepsake
            | Self::Parcel
            | Self::Remains => Other,
        }
    }
}

#[cfg(test)]
mod tests;
