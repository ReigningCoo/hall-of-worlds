//! `ItemKind`: every kind of item. What each is, is the table in `def.rs`.

use serde::{Deserialize, Serialize};

/// A kind of item. Saved by name, so new ones can go anywhere in the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemKind {
    #[serde(alias = "Apple")]
    Fruit, // A fruit or nut (`shared::fruit`), counted, which in its form; saved apples load as one.
    Vegetable, // A vegetable, pulse or grain (`shared::vegetable`), counted: which in its form.
    Fungus, // A mushroom, fungus or lichen (`shared::fungus`), counted: which one is in its form.
    Flour,  // A sack milled from a grain (`shared::flour`), counted: which grain is in its form.
    Egg,    // An egg (`shared::farmyard`), counted: which animal laid it is in its form.
    Log,    // A log of a tree's wood, felled (`shared::woodcutting`): which wood is in its form.
    Kindling, // Split from a log (`shared::woodcutting`), counted: which wood is in its form.
    Ingot, // Stock (`shared::stock`): crafts' in-between materials by the gram; fibre `shared::fibre`.
    Leather, // A tanned skin of an animal: leather, suede, rawhide, buff, fur or parchment.
    Cloth, // A bolt of cloth of a fibre and weave.
    Thread,
    Plank,
    Fibre,
    /// An unstyled blank a craft's steps made (`shared::craft`): its future and history in its form.
    WorkPiece,
    Yeast,        // A yeast (`shared::yeast`): each its own item, with its own clock.
    Dish,         // A dish cooked (`shared::food`), counted in servings: what it is in its form.
    Intermediate, // `shared::food`'s dough, stock, butter, ...: a rest clock in its form.
    Bread,
    DwarvenBread,
    RawMeat,
    /// A cut of meat from a corpse (`shared::butchery`), with quality: animal, name, grams in form.
    Meat,
    AnimalPart, // A corpse's hide, organ, fat or other part (`shared::butchery`), with quality.
    Pet,        // A tame animal for sale (`shared::pet`), becoming a companion when bought.
    PetCollar,  // Pets' tack (`shared::tack`): worn by beasts, their insides a pet's pack.
    PackBelt,
    Saddle,
    Spoiled, // Gone off (`shared::durability`): Rotten Food, Waste or a Spoiled Potion by its form.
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
    Boomerang, // A boomerang (`shared::ranged`): its form says the rest.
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
    // Ranged weapons (`shared::ranged`), each with a form; thrown blades are blades.
    Bow,
    Crossbow,
    Sling,
    ThrowingDart,
    /// Throwing sticks (kylie, valari), saved by this name; throwing clubs are blunt `Club`s.
    ThrowingClub,
    Bolas,
    ThrowingNet,
    Lasso,
    Blowgun,
    SpearThrower,
    // Ammunition (`shared::ranged`, ranged weapons plan PR 2): counted, stacking by its make.
    Arrow,
    CrossbowBolt,
    /// Sling stones, clay shot and lead bullets, told apart by their forms.
    SlingShot,
    BlowgunDart,
    ClayPellet,
    SpearThrowerDart,
    Quiver, // Belt holders for ammunition (`ItemDef::holding`).
    BoltCase,
    ShotPouch,
    BeltHook, // Crossbows' spanning tools, tied to the belt: quicker (`ranged::span_ms`).
    GoatsFoot,
    Windlass,
    Cranequin,
    Boots,
    /// A glass bottle, empty or a potion (`shared::potion`), counted: what it holds is in its form.
    Bottle,
    Cask,
    Tap,
    Vessel,
    Cauldron, // An iron pot, kept for cooking later (no longer an alchemy tool).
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
    FingerlessGloves, // Old: no form, no longer made (gloves are rolled fingerless).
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
    Herb, // A herb (`shared::herb`), counted: which one is in its form.
    HerbPouch,
    /// A lost thing found for a quest: a letter, book, toy (owner: one picture, named for it).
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
    OilPress,
    PaddedChausses,
    PaddedGloves,
    /// A quest's delivery: wrapped in brown paper and tied with string (owner).
    Parcel,
    /// Herbs ground dry (`shared::alchemy`), counted: doses in its form.
    Paste,
    Polearm,
    /// A creature's part brought back for a quest ("kobold scales"), dropped only for the quester.
    Remains,
    // Alchemy's apparatus (`shared::alchemy`), the Cupel once `Crucible`.
    Retort,
    Alembic,
    #[serde(alias = "Crucible")]
    Cupel,
    Filter,
    Pelican,
    Powder, // A Cupel's Powder (`shared::alchemy`), counted like a Paste.
    // Retort solids (`shared::alchemy`), counted, leaning a mixture to Body, Mind or Spirit.
    Salt,
    Sulphur,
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
    Shield, // A shield (`shared::shield`), held in one hand: its form says the rest.
    /// What a campfire leaves when it burns out (`shared::campfire`), counted: for nixtamal later.
    Ash,
    // Kitchen tools (cooking plan PR 8): the Pan, Bowl and Sieve steps'.
    Pan,
    Bowl,
    Sieve,
    Recipe, // A recipe scroll (`shared::recipe`): craft and dish in its form; read, used up.
    SpellScroll, // A spell scroll (`shared::spell_scroll`): a spell's design in its form; learnt.
    // Woodworking tools (woodwork plan PR 1, `item/woodwork_def.rs` says each one's use).
    Saw,
    Froe,
    Drawknife,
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
    /// Wooden furniture as items (woodwork plan PR 6), a kind a piece: see `FurnitureForm`.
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
    Buckle, // Smithing's part items (`shared::part`, smithing plan PR 5): their form says the rest.
    Rivets,
    WeaponHead,
    Arrowheads,
    BoltHeads,
    CaskHoops,
    CrossbowProd,
    Fittings,
    Sheath, // Weapons' holders hung from the belt (`shared::sheath`): length and make in the form.
    Scabbard,
    Frog,
    Tanbark, // Counted raw goods: tanning's (`shared::tanning`), dyeing's (`shared::dyestuff`).
    Alum,
    AlumStone,
    Dyestuff,
    RoundKnife, // Leatherwork's tools and laces (`leather_def.rs`), Tailoring's (`tailor_def.rs`).
    Awl,
    Last,
    Stamps,
    Strap,
    LeatherCord,
    Cards,
    Spindle,
    BandLoom,
    Vat,
    Shears,
    Needle,
    JewellersHammer, // Jewellery's tools (`shared::jewellery`, `jewellery_def.rs`), abrasives.
    Pliers,
    Blowpipe,
    Graver,
    Burnisher,
    Abrasive,
    // Glass and pottery's goods: glass and clay stock, then counted raw goods (`glass_def.rs`).
    Glass,
    Clay,
    Sand,
    Soda,
    Lime,
    Grog,
    Colourant,
    Glaze,
    // Glassblowing's tools (`item/glassblowing_def.rs`), then Pottery's (`item/pottery_def.rs`).
    GlassPot,
    BlowingIron,
    Jacks,
    Pontil,
    WedgingWire,
    TurningTool,
    GlazeMop,
    Trap,         // A trap's device (`shared::trap`): which one is in its form.
    TrapTrigger,  // A tripwire or pressure plate (`shared::trap`), in its form.
    Whetstone,    // A carried sharpening stone (durability plan PR 5): edges are honed on it.
    DragonScales, // A dragon's scales, stock for scale armour (dragons plan PR 1).
}
