//! `Look`: what can be seen of an item, which its picture is kept by, and `look_of`.

use bevy::prelude::*;
use shared::body::{Hair, Layout};

use super::Colours;
use shared::creature::CreatureKind;
use shared::item::Quality;
use shared::item_form::GemForm;
use shared::material::Material;

pub use super::setting_look::RingLook;
pub(super) use super::setting_look::{SettingLook, setting_looks};

mod cells;

use super::looks::{
    ArmsLook, BladeLook, FeetLook, HandsLook, HeadLook, LegsLook, NeckLook, SetLook, ShouldersLook,
    TorsoLook, WaistLook,
};

/// Everything a picture shows. Ids stay out of it, so things that look the same share
/// one picture, and things that change their looks get a new one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Look {
    Gem {
        gem: GemForm,
        quality: Option<Quality>,
    },
    Ring {
        ring: RingLook,
        quality: Option<Quality>,
    },
    /// A necklace, as it hangs round a neck.
    Necklace {
        necklace: super::NecklaceLook,
        quality: Option<Quality>,
    },
    Blade {
        blade: BladeLook,
        quality: Option<Quality>,
    },
    /// A blunt weapon (`blunt.rs`).
    Blunt {
        blunt: super::BluntLook,
        quality: Option<Quality>,
    },
    /// A shield (`shield.rs`).
    Shield {
        shield: super::ShieldLook,
        quality: Option<Quality>,
    },
    /// A ranged weapon (`ranged.rs`).
    Ranged {
        ranged: super::RangedLook,
        quality: Option<Quality>,
    },
    /// A piece of ammunition.
    Ammo(super::AmmoLook),
    /// A belt holder (quiver, bolt case, shot pouch) or a spanning tool.
    Gear(shared::item::ItemKind),
    /// A weapon in the holder hung at the belt just before it in a
    /// character's looks (leatherwork plan PR 2): drawn at the hip with it
    /// (`sheath::hung_on`), never alone or in a hand.
    Sheathed(Box<Look>),
    /// A pair of gauntlets or other hand pieces.
    Hands {
        hands: HandsLook,
        quality: Option<Quality>,
    },
    /// A pair of pauldrons or other shoulder pieces, as worn.
    Shoulders {
        shoulders: ShouldersLook,
        quality: Option<Quality>,
    },
    /// A cuirass or other torso piece, as worn.
    Torso {
        torso: TorsoLook,
        quality: Option<Quality>,
    },
    /// A helmet, coif or arming cap, as worn.
    Head {
        head: HeadLook,
        quality: Option<Quality>,
    },
    /// Vambraces, sleeves or other arm pieces, as worn.
    Arms {
        arms: ArmsLook,
        quality: Option<Quality>,
    },
    /// Greaves, chausses or other leg pieces, as worn.
    Legs {
        legs: LegsLook,
        quality: Option<Quality>,
    },
    /// A fauld, tassets, a skirt or another waist piece, as worn.
    Waist {
        waist: WaistLook,
        quality: Option<Quality>,
    },
    /// Sabatons, mail shoes or foot guards, as worn.
    Feet {
        feet: FeetLook,
        quality: Option<Quality>,
    },
    /// A collar, gorget, bevor, aventail or mantle, as worn.
    Neck {
        neck: NeckLook,
        quality: Option<Quality>,
    },
    /// Shoes, boots, sandals, clogs or slippers, a pair.
    Footwear {
        footwear: super::FootwearLook,
        quality: Option<Quality>,
    },
    /// Underclothes: a shirt, braies, hose, a coif and the rest.
    Under {
        under: super::UnderLook,
        quality: Option<Quality>,
    },
    /// Clothes: a tunic, robe, doublet, bodice or vest so far.
    Clothing {
        clothing: super::ClothingLook,
        quality: Option<Quality>,
    },
    /// A quest's parcel: brown paper and string.
    Parcel,
    /// A quest's keepsake, whatever it is: a bundle in cloth, tied.
    Keepsake,
    /// The Backpack: leather, with a rolled blanket on top (`backpack.rs`).
    Backpack,
    /// The Bag: cloth, gathered by a drawstring (`bag.rs`).
    Bag,
    /// The Pouch: leather, with a flap and a toggle (`pouch.rs`).
    Pouch,
    /// A key: an old mortice or skeleton key, by its lock (`key/`).
    Key(super::KeyLook),
    /// The Keyring: an iron ring with keys on it (`keyring.rs`).
    Keyring,
    /// The Herb Pouch: green linen with a leaf on it (`herb_pouch.rs`).
    HerbPouch,
    /// A pet's tack: collar, panniers or saddle (`tack.rs`).
    Tack(shared::tack::TackForm),
    /// One of brewing's and Alchemy's tools (a cauldron, a mortar and pestle,
    /// a retort, an alembic, a cupel, a filter, a pelican or an oil press) or a tap, by its kind (`tool/`).
    Tool(shared::item::ItemKind),
    /// A ware (a Retort, Alembic, Pelican, Cupel, Crucible, Mortar and
    /// Pestle or Bowl) drawn in what it is made of (`skin.rs`).
    Ware(shared::item::ItemKind, super::Skin),
    /// A sack of flour, by its flour's colour (`flour.rs`).
    Flour(super::FlourLook),
    /// Stock (ingots, leather, cloth, thread, planks) by material and cells (`stock.rs`).
    Stock(super::stock::StockLook),
    /// An egg, by the animal that laid it (`egg.rs`).
    Egg(super::EggLook),
    /// A Dish by its form or an intermediate by its kind, tinted by its foods (`dish/`).
    Dish(super::DishLook),
    /// A crock of yeast, the same for every one (`yeast.rs`).
    Yeast,
    /// A recipe scroll, by its craft: the same for every dish (`scroll.rs`).
    Recipe(super::ScrollLook),
    /// A spell scroll (`shared::spell_scroll`): one picture for every spell.
    SpellScroll,
    /// Salt, Sulphur, Mercury, Ash, Tanbark, Alum, Alum Stone, Sand, Soda,
    /// Lime or Grog, by kind (`salt.rs`, `solids.rs`, `tanning.rs`, `dye.rs`,
    /// `kiln_goods.rs`).
    Solid(shared::item::ItemKind),
    /// Something spoiled, by what it spoiled into (`spoiled.rs`).
    Spoiled(shared::durability::Spoils),
    /// A bought dyestuff, by which (`dye.rs`).
    Dyestuff(shared::dyestuff::Dyestuff),
    /// A colourant's powder, by which (`kiln_goods.rs`).
    Colourant(shared::glass::Colourant),
    /// A pot of glaze, by which (`kiln_goods.rs`).
    Glaze(shared::clay::Glaze),
    /// A cask, by its size and wood (`cask.rs`).
    Cask(shared::cask::CaskLook),
    /// A piece of furniture, by its design, size and wood (`furniture.rs`).
    Furniture(shared::furniture::FurnitureForm),
    /// A smith's part, by what it is, its metal and quality (`part.rs`).
    Part(super::PartLook),
    /// A strap, leather cord or thong, by its leather (`lace.rs`).
    Lace(super::LaceLook),
    /// A trap or trigger as it is carried, by which it is (`trap.rs`).
    Trap(super::trap::TrapLook),
    /// A sheath, scabbard or frog (`sheath.rs`), and hung at a hip.
    Sheath(super::SheathLook),
    /// A smith's blank, by which it is, its metal and cells (`blank.rs`).
    Blank(super::BlankLook),
    /// A jewellery blank, by which it is, its metal and cells (`jewel_blank.rs`).
    JewelBlank(super::JewelBlankLook),
    /// A log, by its wood (`log.rs`).
    Log(Material),
    /// Kindling, by its wood (`log.rs`).
    Kindling(Material),
    /// A vessel, by which it is (`vessel.rs`), and its material and finish
    /// when not its kind's usual look (`skin.rs`).
    Vessel(shared::vessel::VesselKind, Option<super::Skin>),
    /// A part taken from a corpse: a cut by its shape and meat, a hide in its
    /// coat (`butchered/`).
    Butchered(super::ButcheredLook),
    /// Bread, Dwarven Bread or Raw Meat: placeholders (`food.rs`).
    Food(shared::item::ItemKind),
    /// A fruit or nuts, or a big fruit's slice, by fruit and variant (`fruit.rs`).
    Fruit(super::FruitItemLook),
    /// A vegetable, pulse or grain, or a slice, by vegetable and variant (`vegetable.rs`).
    Vegetable(super::VegetableItemLook),
    /// A mushroom, fungus or lichen, or a slice, by fungus and variant (`fungus.rs`).
    Fungus(super::FungusItemLook),
    /// A herb: the part used, by herb and variant (`herb.rs`).
    Herb(super::HerbLook),
    /// A bottle, empty or a potion: its shape, glass and stopper from its look
    /// seed, and its liquid from its contents alone, none when empty (`bottle/`).
    Bottle {
        bottle: super::BottleLook,
        liquid: Option<super::LiquidLook>,
    },
    /// An ointment: a tin of salve coloured by its doses alone, as a potion of
    /// them would be (`ointment.rs`).
    Ointment(Option<super::LiquidLook>),
    /// A paste: a heap in a clay dish coloured by its doses alone (`paste.rs`).
    Paste(Option<super::LiquidLook>),
    /// A powder, coloured by its doses (`powder.rs`).
    Powder(Option<super::LiquidLook>),
    /// A copper, silver or gold coin, by its metal: one picture whatever the
    /// count (`coin/`).
    Coin(Material),
    /// An armour set: its pieces as worn together.
    Set {
        set: SetLook,
        quality: Option<Quality>,
    },
    /// A character of a kind that stands on two legs, wearing these (their own
    /// looks), innermost first: what its token shows.
    Character {
        kind: CreatureKind,
        worn: Vec<Look>,
        colours: Colours,
        hair: Hair,
        /// How tall it stands beside its kind's usual height, in thousandths
        /// (`Appearance::height_share`).
        height: i32,
    },
    /// A bare body standing as its layout says, with its parts, drawn as tall as
    /// `height` millimetres beside a person (up to a person's height): what worn things
    /// are built on, and later a character with what it wears.
    Body {
        layout: Box<Layout>,
        height: i32,
        colours: Colours,
        hair: Hair,
        /// The tack it wears, drawn on its model (`shared::tack`).
        tack: Option<shared::tack::TackForm>,
    },
    /// A body part of the way to becoming another, bare, filling a square picture as
    /// a token's: a creature changing its kind.
    Morph(Box<super::MorphLook>),
    /// A `Character`, drawn standing in a tall picture to the same scale as every
    /// other playable kind's, so their heights can be compared (`portrait_look`).
    Portrait(Box<Look>),
}

impl Look {
    /// The most cells it reaches along either side.
    pub fn longest(&self) -> u8 {
        let (wide, long) = self.cells();
        wide.max(long)
    }

    /// How big its picture is, given how many pixels its longest side has.
    pub fn picture_size(&self, pixels: u32) -> UVec2 {
        let (wide, long) = self.cells();
        let longest = self.longest() as u32;
        UVec2::new(wide as u32, long as u32) * pixels / longest
    }
}
