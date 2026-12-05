//! What each kind of building sells, and how long each quality takes to make.

use super::MINUTES_PER_DAY;
use crate::item::{ItemKind, Quality};
use crate::site::BuildingKind;

/// What a kind of building sells, with how much each weighs: nothing if it isn't
/// a shop. Fruit and vegetables are what is grown near the town
/// (`shared::produce`, by the server).
pub fn sells(kind: BuildingKind) -> &'static [(ItemKind, u64)] {
    use ItemKind::{
        Alembic, Alum, AlumStone, Anvil, ArmingCap, ArmingVest, Arrow, Arrowheads, Awl, Backpack,
        Bag, BandLoom, Belt, BeltHook, Blowgun, BlowgunDart, Bolas, BoltCase, Boomerang, Boots,
        Bottle, Bow, Bowl, Braies, BreastBand, Buckle, Cap, Cards, Cask, CaskHoops, Cauldron,
        ChainWeapon, Chisel, ClayPellet, Cloak, Clogs, Cloth, Club, Cranequin, Crossbow,
        CrossbowBolt, Cupel, DrawPlate, Drawknife, Dyestuff, Egg, Fibre, FightingStick, Files,
        Filter, Fittings, Flail, Flour, Froe, Frog, Fruit, Gauntlets, Gloves, GoatsFoot,
        Grindstone, Hammer, Hat, Headcloth, Headdress, HerbPouch, Hood, Hose, Ingot, Keyring,
        Knuckles, Lantern, Lasso, Last, Leather, LeatherCord, LinenCoif, Loincloth, Mace,
        MailPliers, Mercury, MortarAndPestle, Moulds, Necklace, Neckwear, Needle, OilPress,
        PaddedChausses, PaddedGloves, Pan, Pelican, Petticoat, Plank, Pouch, Quiver, Recipe,
        Retort, Ring, Rivets, RoundKnife, Sandals, Saw, Scabbard, Shawl, Shears, Sheath, Shirt,
        Shoes, ShotPouch, Sieve, SlackTub, Sling, SlingShot, Slippers, SmallAnvil, SmallBox,
        SmithsCrucible, Socks, SpearThrower, SpearThrowerDart, Spindle, Staff, Stakes, Stamps,
        Strap, Sulphur, Surcoat, SwageBlock, Sword, Tabard, Tanbark, Tap, Thread, ThrowingClub,
        ThrowingDart, ThrowingNet, Tongs, Trousers, Vat, Vegetable, Vessel, Vise, Whetstone, Whip,
        Wimple, Windlass, Yeast,
    };
    match kind {
        // Its blunt weapons are work tools (`give_stock_form`): hammers,
        // pickaxes, a crowbar, a shovel, a threshing flail.
        BuildingKind::Blacksmith => &[
            (Sword, 2),
            (Hammer, 2),
            (Club, 1),
            (Staff, 1),
            (Flail, 1),
            (Gauntlets, 2),
            (Lantern, 1),
            (Keyring, 1),
            (Cauldron, 1),
            (Pan, 1),
            // Stock for crafts (crafting foundations PR 1).
            (Ingot, 2),
            // Smithing's tools (smithing plan PR 1); hammers are above.
            (Anvil, 1),
            (SmallAnvil, 1),
            (SlackTub, 1),
            (Grindstone, 1),
            (Whetstone, 1),
            (Tongs, 1),
            (SwageBlock, 1),
            (Stakes, 1),
            (DrawPlate, 1),
            (MailPliers, 1),
            (Files, 1),
            (Vise, 1),
            (SmithsCrucible, 1),
            (Moulds, 1),
            // Smiths' parts for other crafts (smithing plan PR 5).
            (Buckle, 1),
            (Rivets, 1),
            (Arrowheads, 1),
            (CaskHoops, 1),
            (Fittings, 1),
        ],
        // Their bottles hold waters and oils (`bottled`); fruit and
        // vegetables are what is grown near the town (`shared::produce`).
        // Yeast until towns have bakers (drinks PR 4); eggs, and milk and
        // honey in bottles, until there are farm shops or general stores
        // (cooking PR 3), of animals kept near the town (`shared::produce`).
        BuildingKind::Herbalist => &[
            (Fruit, 3),
            (Vegetable, 3),
            (Egg, 2),
            (Bottle, 2),
            (Pouch, 1),
            (HerbPouch, 1),
            (MortarAndPestle, 1),
            (Retort, 1),
            (Alembic, 1),
            // An alchemist's crucible: the blacksmith sold it while it was
            // called the Crucible (smithing plan PR 1).
            (Cupel, 1),
            (Filter, 1),
            (Pelican, 1),
            (Sulphur, 1),
            (Mercury, 1),
            (Vessel, 1),
            (Yeast, 1),
            // For Alum and dyes in the Alchemy panel (tailoring plan PR 1).
            (AlumStone, 1),
            (Dyestuff, 1),
        ],
        BuildingKind::Carpenter => &[
            (SmallBox, 2),
            (Club, 1),
            (Staff, 1),
            (FightingStick, 1),
            (Boomerang, 1),
            (ThrowingClub, 1),
            (SpearThrower, 1),
            (Blowgun, 1),
            (BlowgunDart, 1),
            (ClayPellet, 1),
            (SpearThrowerDart, 1),
            (Clogs, 1),
            (OilPress, 1),
            (Cask, 1),
            (Tap, 1),
            (Vessel, 1),
            (Bowl, 1),
            (Sieve, 1),
            (Plank, 2),
            // Woodwork's tools (woodwork plan PR 1); the hammer is a Mallet
            // (`give_stock_form`).
            (Saw, 1),
            (Froe, 1),
            (Drawknife, 1),
            (Chisel, 1),
            (Hammer, 1),
        ],
        BuildingKind::Tailor => &[
            (Shirt, 3),
            (Braies, 2),
            (Hose, 2),
            (Trousers, 3),
            (Socks, 2),
            (Petticoat, 1),
            (BreastBand, 1),
            (Loincloth, 1),
            (LinenCoif, 1),
            (Wimple, 1),
            (Bag, 1),
            (Hat, 2),
            (Hood, 2),
            (Cap, 2),
            (Headcloth, 2),
            (Headdress, 1),
            (Neckwear, 1),
            (Shawl, 1),
            (Cloak, 1),
            // Some rolled fingerless or as mittens.
            (Gloves, 2),
            (PaddedGloves, 1),
            (ArmingCap, 1),
            (ArmingVest, 1),
            (PaddedChausses, 1),
            (Surcoat, 1),
            (Tabard, 1),
            (Slippers, 1),
            (Cloth, 2),
            (Thread, 2),
            // Raw fibre and dyestuffs (tailoring plan PR 1): shearing and
            // growing wait for the gathering plan.
            (Fibre, 2),
            (Dyestuff, 1),
            // Tailoring's tools (tailoring plan PR 3).
            (Cards, 1),
            (Spindle, 1),
            (BandLoom, 1),
            (Vat, 1),
            (Shears, 1),
            (Needle, 1),
        ],
        BuildingKind::Leatherworker => &[
            (Belt, 2),
            (Boots, 2),
            (Shoes, 2),
            (Sandals, 1),
            (Pouch, 2),
            (Backpack, 1),
            (Gloves, 1),
            (Vessel, 1),
            (Whip, 1),
            (Sling, 1),
            (SlingShot, 1),
            (ShotPouch, 1),
            (Quiver, 1),
            // Weapons' holders hung from the belt (`shared::sheath`).
            (Sheath, 2),
            (Scabbard, 1),
            (Frog, 1),
            (Bolas, 1),
            (Lasso, 1),
            (ThrowingNet, 1),
            (Leather, 2),
            // What goes into a Tannery's Vat with a hide (`shared::tanning`).
            (Tanbark, 2),
            (Alum, 1),
            // Leatherwork's tools and parts (leatherwork plan PR 4): cords
            // and thongs for necklaces (owner), straps.
            (RoundKnife, 1),
            (Awl, 1),
            (Last, 1),
            (Stamps, 1),
            (LeatherCord, 2),
            (Strap, 1),
        ],
        // Bows and what is shot or thrown (ranged weapons plan PR 1), arrows
        // and bolts in sheaves with their holders (PR 2; `ranged::Ammo::bundle`).
        BuildingKind::Fletcher => &[
            (Bow, 4),
            (Arrow, 4),
            (Quiver, 2),
            (Crossbow, 1),
            (CrossbowBolt, 2),
            (BoltCase, 1),
            (ThrowingDart, 1),
            (Boomerang, 1),
        ],
        // Crossbows with their bolts and spanning tools; maces, war hammers,
        // flails and the like, never tools (`give_stock_form`).
        BuildingKind::Weaponsmith => &[
            (Sword, 2),
            (Scabbard, 1),
            (Sheath, 1),
            (Mace, 2),
            (Hammer, 1),
            (Flail, 1),
            (ChainWeapon, 1),
            (Knuckles, 1),
            (Crossbow, 1),
            (CrossbowBolt, 1),
            (BeltHook, 1),
            (GoatsFoot, 1),
            (Windlass, 1),
            (Cranequin, 1),
            (ThrowingDart, 1),
            (Boomerang, 1),
        ],
        BuildingKind::Armoursmith => super::armoursmith::ARMOURSMITH,
        BuildingKind::PotionShop => &[
            (Bottle, 3),
            (Fruit, 1),
            (SmallBox, 1),
            (MortarAndPestle, 1),
            (Retort, 1),
            (Alembic, 1),
            (Cupel, 1),
            (Filter, 1),
            (Pelican, 1),
            (Sulphur, 1),
            (Mercury, 1),
        ],
        // Recipe scrolls of any real dish (`shared::recipe`), rolled from the
        // item's seed; inns and taverns keep a few from their kitchens.
        BuildingKind::ScrollShop => &[(Recipe, 3), (Lantern, 1), (SmallBox, 1)],
        BuildingKind::Inn | BuildingKind::Tavern => &[(Recipe, 1)],
        // Jewellery's tools, ingots, gems and abrasives (`jewellers.rs`).
        BuildingKind::Jeweller => super::jewellers::JEWELLER,
        BuildingKind::GemCutter => super::jewellers::GEM_CUTTER,
        BuildingKind::BlackMarket => &[
            (Sword, 1),
            (Knuckles, 1),
            (Ring, 1),
            (Necklace, 1),
            (Cloak, 1),
        ],
        // Flour of grains grown near the town (`shared::produce`); his own
        // setting is in `Shop` (`MILLER_MOST`).
        BuildingKind::Miller => &[(Flour, 1)],
        // Clay, glass and their goods (glass and pottery plan PR 1,
        // `workshops.rs`).
        BuildingKind::Potter => super::workshops::POTTER,
        BuildingKind::Glassworks => super::workshops::GLASSWORKS,
        _ => &[],
    }
}

/// How many steps better than Common this is, or worse.
pub(super) const fn steps_from_common(quality: Quality) -> i64 {
    quality as i64 - Quality::Common as i64
}

/// How long something of this quality takes to make, in game minutes, before
/// anything else. Nothing here makes artifacts: they take a questline.
pub(super) const fn base_minutes(quality: Quality) -> u64 {
    match quality {
        Quality::Poor => 30,
        Quality::Common => 60,
        Quality::Uncommon => 4 * 60,
        Quality::Rare => MINUTES_PER_DAY,
        Quality::Epic => 7 * MINUTES_PER_DAY,
        Quality::Legendary | Quality::Artifact => 30 * MINUTES_PER_DAY,
    }
}

/// How likely something in stock is to be the one sold, as a weight: the better,
/// the longer it stays, but a legendary still goes half as readily as a common.
pub(super) const fn sell_weight(quality: Quality) -> u64 {
    match quality {
        Quality::Poor => 110,
        Quality::Common => 100,
        Quality::Uncommon => 88,
        Quality::Rare => 75,
        Quality::Epic => 62,
        Quality::Legendary | Quality::Artifact => 50,
    }
}
