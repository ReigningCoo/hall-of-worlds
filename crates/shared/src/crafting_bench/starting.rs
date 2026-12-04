//! The tools a generated bench starts with: the fewest that make it useful,
//! more in grander sites, rolled from hashes for the server to make once.

use super::Craft;
use crate::creature::Size;
use crate::furniture::{Furniture, Piece};
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{Limits, give_commission};
use crate::poi::PoiKind;
use crate::rng::Seed;
use crate::woodwork::MALLET;

/// A one-handed axe's name, for an axe made for a Workbench.
const HATCHET: &str = "Hatchet";

/// Each tool a site of `kind` may start with on a bench of `craft`, and how
/// likely, in percent (owner's, chances Claude's first guesses): a herbalist
/// a Mortar and Pestle; a tower a Retort too; a castle besides half the time
/// an Alembic, and a quarter of the time each a Cupel, Filter and Pelican;
/// a Hearth or Range a Pan and Cauldron and perhaps more kitchen tools; a
/// Forge an Anvil and Slack Tub and mostly a Grindstone; a Leatherworker's
/// Bench a Round Knife and Awl and perhaps a Last and Stamps; a Spinning
/// Wheel Cards and mostly a Spindle; a Tailor's Table the Shears and Needle
/// and half the time a Vat; a Jeweller's Bench a Jeweller's Hammer and
/// Pliers and perhaps the rest.
fn chances(craft: Craft, kind: PoiKind) -> &'static [(ItemKind, u64)] {
    use ItemKind::{
        Alembic, Anvil, Awl, BlowingIron, Blowpipe, Bowl, Burnisher, Cards, Cauldron, Chisel,
        Cupel, DrawPlate, Drawknife, Filter, Froe, GlassPot, GlazeMop, Graver, Grindstone, Hammer,
        Jacks, JewellersHammer, Knife, Last, MortarAndPestle, Needle, Pan, Pelican, Pliers, Pontil,
        Retort, RoundKnife, Saw, Shears, Sieve, SlackTub, SmithsCrucible, Spindle, Stamps,
        TurningTool, Vat, WedgingWire,
    };
    match (craft, kind) {
        (Craft::Alchemy, PoiKind::StoneTower) => &[(MortarAndPestle, 100), (Retort, 100)],
        (Craft::Alchemy, PoiKind::Castle) => &[
            (MortarAndPestle, 100),
            (Retort, 100),
            (Alembic, 50),
            (Cupel, 25),
            (Filter, 25),
            (Pelican, 25),
        ],
        (Craft::Alchemy, _) => &[(MortarAndPestle, 100)],
        // A Tannery's Vat is its own: no tools.
        // A Loom's loom is its own too, as a Lapidary Wheel's Lap and a
        // Kiln's firing.
        (Craft::Stove | Craft::Tannery | Craft::Loom | Craft::LapidaryWheel | Craft::Kiln, _) => {
            &[]
        }
        // A Jeweller's Bench: a hammer and pliers always, the rest
        // sometimes (Claude's first guesses).
        (Craft::JewellersBench, _) => &[
            (JewellersHammer, 100),
            (Pliers, 100),
            (Blowpipe, 75),
            (Burnisher, 60),
            (SmithsCrucible, 50),
            (DrawPlate, 50),
            (Graver, 40),
        ],
        // A Glass Furnace: a pot and a blowing iron always, the rest mostly
        // (Claude's first guesses).
        (Craft::GlassFurnace, _) => &[
            (GlassPot, 100),
            (BlowingIron, 100),
            (Jacks, 75),
            (Pontil, 60),
        ],
        // A Potter's Wheel: a wedging wire always, a turning tool mostly, a
        // glaze mop half the time (Claude's first guesses).
        (Craft::PottersWheel, _) => &[(WedgingWire, 100), (TurningTool, 75), (GlazeMop, 50)],
        // A Spinning Wheel: cards always, a spindle mostly; a Tailor's
        // Table: shears and a needle always, a vat half the time (Claude's
        // first guesses).
        (Craft::SpinningWheel, _) => &[(Cards, 100), (Spindle, 75)],
        (Craft::TailorTable, _) => &[(Shears, 100), (Needle, 100), (Vat, 50)],
        // A Forge: an anvil and a slack tub always, a grindstone mostly
        // (Claude's first guesses).
        (Craft::Forge, _) => &[(Anvil, 100), (SlackTub, 100), (Grindstone, 75)],
        // A Leatherworker's Bench: a round knife and an awl always, a last
        // and stamps sometimes (Claude's first guesses).
        (Craft::LeatherBench, _) => &[(RoundKnife, 100), (Awl, 100), (Last, 50), (Stamps, 30)],
        // A Workbench: a saw and a mallet always, the rest more often in
        // castles (Claude's first guesses). Never an axe: players bring
        // their own.
        (Craft::Workbench, PoiKind::Castle) => &[
            (Saw, 100),
            (Hammer, 100),
            (Chisel, 100),
            (Drawknife, 50),
            (Froe, 50),
        ],
        (Craft::Workbench, _) => &[
            (Saw, 100),
            (Hammer, 100),
            (Chisel, 50),
            (Drawknife, 25),
            (Froe, 25),
        ],
        // Hearths: a pan and a pot always, the rest more often in grander
        // sites (Claude's first guesses).
        (Craft::Hearth | Craft::Range, PoiKind::Castle | PoiKind::Fort) => &[
            (Pan, 100),
            (Cauldron, 100),
            (Bowl, 100),
            (Knife, 75),
            (Sieve, 50),
            (MortarAndPestle, 50),
        ],
        (Craft::Hearth | Craft::Range, _) => &[
            (Pan, 100),
            (Cauldron, 100),
            (Bowl, 60),
            (Knife, 40),
            (Sieve, 25),
            (MortarAndPestle, 20),
        ],
    }
}

/// What `bench` (on level `index` of a site of `kind` from its map `seed`)
/// starts with: each tool's kind and quality, rolled as drops' are (mostly
/// Common; never an artifact). Nothing for a piece that is not a bench.
pub fn starting_tools(
    kind: PoiKind,
    seed: Seed,
    index: u32,
    bench: &Piece,
) -> Vec<(ItemKind, Quality)> {
    let Furniture::CraftingBench { craft } = bench.furniture else {
        return Vec::new();
    };
    let at = [i64::from(index), bench.at.0, bench.at.1];
    let mut rng = Seed::new(seed.derive("crafting bench tools").at(&at)).rng();
    let mut tools = Vec::new();
    for &(tool, percent) in chances(craft, kind) {
        let roll = rng.range_u64(0, 100);
        let quality = match Quality::roll(&mut rng) {
            Quality::Artifact => Quality::Legendary,
            quality => quality,
        };
        if roll < percent {
            tools.push((tool, quality));
        }
    }
    tools
}

/// A new tool of `kind` and `quality` for a bench, as the server makes the
/// starting ones and the developer's: a hammer for a Workbench is the Mallet
/// (`woodwork::MALLET`) and an axe a Hatchet (one-handed), anything else as
/// `Item::new` makes it.
pub fn new_tool(id: Id, kind: ItemKind, quality: Quality) -> Item {
    let mut item = Item::new(id, kind);
    item.quality = Some(quality);
    let name = match kind {
        ItemKind::Hammer => MALLET,
        ItemKind::Axe => HATCHET,
        _ => return item,
    };
    let made = give_commission(&mut item, name, Size::Medium, &Limits::NONE);
    debug_assert!(made, "a row of its own makes it");
    item
}
