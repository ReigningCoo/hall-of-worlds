//! `ItemKind`: every kind of item. What each is, is the table in `def.rs`.

use serde::{Deserialize, Serialize};

/// A kind of item. Saved by name, so new ones can go anywhere in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemKind {
    /// A fruit or nut (`shared::fruit`), counted: which one is in its form.
    /// Saved apples load as fruit, given the apple's form (`item::Saved`).
    #[serde(alias = "Apple")]
    Fruit,
    /// A vegetable, pulse or grain (`shared::vegetable`), counted: which one is in its form.
    Vegetable,
    /// A mushroom, fungus or lichen (`shared::fungus`), counted: which one is in its form.
    Fungus,
    /// A sack of flour milled from a grain (`shared::flour`), counted: which grain is in its form.
    Flour,
    /// An egg (`shared::farmyard`), counted: which animal laid it is in its form.
    Egg,
    /// A log of a tree's wood, felled (`shared::woodcutting`): which wood is in its form.
    Log,
    /// Kindling split from a log (`shared::woodcutting`), counted: which wood is in its form.
    Kindling,
    // Stock (`shared::stock`): in-between materials crafts work from, each piece its own
    // item keeping its grams, with quality; what it is is in its form.
    /// A cast bar of a metal.
    Ingot,
    /// A tanned skin of an animal: leather, suede, rawhide, buff or fur.
    Leather,
    /// A bolt of cloth of a fibre and weave.
    Cloth,
    /// A skein of thread of a fibre.
    Thread,
    /// A sawn plank of a wood.
    Plank,
    /// An unstyled blank a craft's steps made (`shared::craft`): its future and history in its form.
    WorkPiece,
    /// A yeast (`shared::yeast`): each its own item, with its own clock.
    Yeast,
    /// A dish cooked (`shared::food`), counted in servings: what it is in its form.
    Dish,
    /// An intermediate (`shared::food`: dough, stock, butter, ...), each its
    /// own item with a rest clock in its form.
    Intermediate,
    Bread,
    DwarvenBread,
    RawMeat,
    /// A cut of meat taken from a corpse (`shared::butchery`), with quality:
    /// its animal, name and weight are in its form.
    Meat,
    /// A hide, organ, fat or other part taken from a corpse
    /// (`shared::butchery`), with quality: what it is is in its form.
    AnimalPart,
    ArmArmour,
    ArmingCap,
    ArmingVest,
    ArmourCoat,
    Aventail,
    Axe,
    Backpack,
    Bag,
    BagOfHolding,
    Barding,
    Belt,
    BevoredHelm,
    Bevor,
    /// A boomerang (`shared::ranged`): its form says the rest.
    Boomerang,
    // Blunt weapons (`shared::blunt`), each rolled with a form.
    Club,
    Mace,
    Hammer,
    Flail,
    ChainWeapon,
    Staff,
    FightingStick,
    Whip,
    Knuckles,
    // Ranged weapons (`shared::ranged`), each rolled with a form; thrown
    // blades (javelins, throwing knives and axes) are blades.
    Bow,
    Crossbow,
    Sling,
    ThrowingDart,
    /// Throwing sticks (kylie, valari), still saved by this name; throwing
    /// clubs are blunt `Club`s now (blunt weapons plan PR 4).
    ThrowingClub,
    Bolas,
    ThrowingNet,
    Lasso,
    Blowgun,
    SpearThrower,
    // Ammunition (`shared::ranged`, ranged weapons plan PR 2): counted, its
    // form saying its make, so stacking by it.
    Arrow,
    CrossbowBolt,
    /// Sling stones, clay shot and lead bullets, told apart by their forms.
    SlingShot,
    BlowgunDart,
    ClayPellet,
    SpearThrowerDart,
    // Belt holders for ammunition (`ItemDef::holding`).
    Quiver,
    BoltCase,
    ShotPouch,
    // Spanning tools for crossbows, tied to the belt (`ItemDef::belt_tool`):
    // only quicker, never needed (`ranged::span_ms`).
    BeltHook,
    GoatsFoot,
    Windlass,
    Cranequin,
    Boots,
    /// A glass bottle, empty or a potion (`shared::potion`), counted: what it holds is in its form.
    Bottle,
    /// A wooden cask holding a liquid by the litre (`shared::cask`): its
    /// size, wood and what is in it are in its form.
    Cask,
    /// A brass tap, knocked into a cask to draw from it (`shared::pour`).
    Tap,
    /// A drinking vessel or a jug, holding a liquid by the millilitre
    /// (`shared::vessel`): which one and what is in it are in its form.
    Vessel,
    /// An iron pot, kept for cooking later (no longer an alchemy tool).
    Cauldron,
    Caparison,
    Chausses,
    Cloak,
    Clogs,
    Coif,
    Collar,
    /// Saved items of the old `Coin` load as copper.
    #[serde(alias = "Coin")]
    CopperCoin,
    GoldCoin,
    SilverCoin,
    Corslet,
    CuirassierTassets,
    Dagger,
    DemiGauntlets,
    /// Old fingerless gloves: no form, no longer made (gloves are rolled fingerless).
    FingerlessGloves,
    FootArmour,
    FullArmour,
    Gambeson,
    Gauntlets,
    Gem,
    Gloves,
    Gorget,
    HalfArmour,
    Hat,
    Helmet,
    /// A herb (`shared::herb`), counted: which one is in its form.
    Herb,
    /// A holder for herbs on the belt (`bag_def.rs`).
    HerbPouch,
    /// Something someone lost, found for a quest: a letter, a book, a toy
    /// (owner: one picture for all, named for what it is).
    Keepsake,
    Key,
    Keyring,
    Knife,
    Lantern,
    LegArmour,
    Longsword,
    Mantle,
    /// The Mortar apparatus (`shared::alchemy`): herbs ground.
    MortarAndPestle,
    Necklace,
    /// Herbs and an oil ground together (`shared::brewing`), counted: its doses are in its form.
    Ointment,
    /// A small screw press for oil (`ability::Ability::PressOil`).
    OilPress,
    PaddedChausses,
    PaddedGloves,
    /// A quest's delivery: wrapped in brown paper and tied with string (owner).
    Parcel,
    /// Herbs ground dry (`shared::alchemy`), counted: doses in its form.
    Paste,
    Polearm,
    /// A part of a creature brought back for a quest ("kobold scales"),
    /// dropped only for the quester (owner).
    Remains,
    /// The Retort apparatus (`shared::alchemy`): liquids infused.
    Retort,
    /// The Alembic apparatus (`shared::alchemy`): liquids distilled.
    Alembic,
    /// The Cupel apparatus (`shared::alchemy`, "an alchemist's crucible"): calcining into
    /// a Powder. Called `Crucible` until smithing plan PR 1, so that name still loads.
    #[serde(alias = "Crucible")]
    Cupel,
    /// The Filter apparatus (`shared::alchemy`): filtered through a Powder.
    Filter,
    /// The Pelican apparatus (`shared::alchemy`): circulation, raising a product's purity.
    Pelican,
    /// A Cupel's Powder (`shared::alchemy`), counted like a Paste.
    Powder,
    /// What distilling Salt Water leaves (`shared::alchemy`), counted: a
    /// Retort solid leaning a mixture to the Body row.
    Salt,
    /// A Retort solid (`shared::alchemy`) leaning a mixture to the Mind row; sold only, counted.
    Sulphur,
    /// Quicksilver in a little stoppered phial: a Retort solid (`shared::alchemy`) leaning
    /// a mixture to the Spirit row; sold only, counted.
    Mercury,
    Pouch,
    Ring,
    Sandals,
    Shoes,
    ShortSword,
    ShoulderArmour,
    Slippers,
    SmallBox,
    Socks,
    Spear,
    Stone,
    Surcoat,
    Sword,
    TShirt,
    Tabard,
    TorsoArmour,
    Trousers,
    WaistArmour,
    // Underclothes (`underclothes`), Skin layer.
    Braies,
    BreastBand,
    Hose,
    LinenCoif,
    Loincloth,
    Petticoat,
    Shirt,
    Wimple,
    // Clothes with forms (`clothing`), Middle layer.
    Bodice,
    Doublet,
    Robe,
    Tunic,
    Vest,
    // Trousers, Belt, Gloves and Hat (above) have forms too.
    Skirt,
    Hood,
    Cap,
    Headcloth,
    Headdress,
    Neckwear,
    Shawl,
    /// A shield (`shared::shield`), held in one hand: its form says the rest.
    Shield,
    /// What a campfire leaves when it burns out (`shared::campfire`), counted: for nixtamal later.
    Ash,
    /// A kitchen tool (cooking plan PR 8): a frying pan, the Pan step's.
    Pan,
    /// A kitchen tool: a mixing bowl, the Bowl step's.
    Bowl,
    /// A kitchen tool: a sieve, the Sieve step's.
    Sieve,
    /// A recipe scroll (`shared::recipe`): its form says which craft and
    /// dish; read into the recipe book, which uses it up.
    Recipe,
    /// A woodworking tool (woodwork plan PR 1): a saw, the Saw step's.
    Saw,
    /// A woodworking tool: a froe, riving logs into staves and billets.
    Froe,
    /// A woodworking tool: a drawknife, shaving (planing and tillering too).
    Drawknife,
    /// A woodworking tool: a chisel, carving (boring too).
    Chisel,
    // Smithing's tools (smithing plan PR 1, `item/smithing_def.rs` says each one's use).
    Anvil,
    SmallAnvil,
    SlackTub,
    Grindstone,
    Tongs,
    SwageBlock,
    Stakes,
    DrawPlate,
    MailPliers,
    Files,
    Vise,
    /// "Crucible": a smith's, not Alchemy's Cupel, which was called Crucible.
    SmithsCrucible,
    Moulds,
    /// Wooden furniture carried as items (woodwork plan PR 6), one kind a kind
    /// of piece: its form (`furniture::FurnitureForm`) says the rest.
    Table,
    Chair,
    Bench,
    Workbench,
    AlchemyBench,
    CaskRack,
    BottleRack,
    BarCounter,
    Chest,
    Wardrobe,
    Bed,
    GamesTable,
    StandingBarrel,
    Crates,
    Candles,
}
