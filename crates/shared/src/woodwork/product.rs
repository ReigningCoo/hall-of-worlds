//! What Woodwork makes from a draft, wholly of wood (woodwork plan PR 2;
//! furniture since PR 6; wooden blunt weapons since PR 8, shields since PR 9;
//! those with Smithing's metal parts are `FITTED`, PR 10):
//! which blanks go in the input boxes, the tools it needs, and what suits it.
//! Claude's first guesses, to tune by playing.

use super::{BLUNT_ROLL_WOOD, Blank, Fit, SHIELD_ROLL_WOOD, Tool};
use crate::item::ItemKind;
use crate::material::Material;

/// One thing Woodwork makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Product {
    pub kind: ItemKind,
    /// The blank each input box takes, in order (more than one only with a
    /// Mallet to join them).
    pub parts: &'static [Blank],
    /// The tools its row must have, in any order; more add steps.
    pub tools: &'static [Tool],
    /// Its staves or rim are steam-bent: the Mallet's step at a fire.
    pub bends: bool,
    /// Worse made from green wood (owner: joinery, casks and bows).
    pub wants_seasoned: bool,
    /// How many one process makes (ammunition and darts by the dozen).
    pub batch: u32,
    /// The metal parts it must have, in their boxes after the wood, in
    /// order (`FITTED` only: PR 10).
    pub metal: &'static [Fit],
    /// Metal fittings it may also have, each at most once.
    pub extras: &'static [Fit],
}

pub(super) const fn product(
    kind: ItemKind,
    parts: &'static [Blank],
    tools: &'static [Tool],
) -> Product {
    Product {
        kind,
        parts,
        tools,
        bends: false,
        wants_seasoned: false,
        batch: 1,
        metal: &[],
        extras: &[],
    }
}

pub(super) const fn seasoned(product: Product) -> Product {
    Product {
        wants_seasoned: true,
        ..product
    }
}

pub(super) const fn bent(product: Product) -> Product {
    Product {
        bends: true,
        ..seasoned(product)
    }
}

pub(super) const fn dozen(product: Product) -> Product {
    Product {
        batch: 12,
        ..product
    }
}

use Blank::{Billet, Board, Shaft, Stave};
use ItemKind as K;
use Tool::{Axe, Chisel, Drawknife, Lathe, Mallet, Saw};

/// Every product, in the order the panel lists them.
pub const PRODUCTS: [Product; 40] = [
    // Self bows; horn-and-sinew ones are wood at the core.
    seasoned(product(K::Bow, &[Stave], &[Axe, Drawknife])),
    // A wooden prod joined to a wooden stock.
    seasoned(product(
        K::Crossbow,
        &[Stave, Board],
        &[Drawknife, Chisel, Mallet],
    )),
    // Shafts with Blunt and Fire heads; the Chisel shapes the head.
    dozen(product(K::Arrow, &[Shaft], &[Drawknife, Chisel])),
    dozen(product(K::CrossbowBolt, &[Shaft], &[Drawknife, Chisel])),
    dozen(product(K::BlowgunDart, &[Shaft], &[Drawknife])),
    dozen(product(K::SpearThrowerDart, &[Shaft], &[Drawknife])),
    // Bored through with the Chisel.
    product(K::Blowgun, &[Billet], &[Drawknife, Chisel]),
    product(K::Boomerang, &[Board], &[Saw, Drawknife]),
    product(K::SpearThrower, &[Board], &[Saw, Chisel]),
    seasoned(product(
        K::BoltCase,
        &[Board, Board],
        &[Saw, Chisel, Mallet],
    )),
    // Wooden hoops: staves bent over a fire, perhaps toasted.
    bent(product(K::Cask, &[Stave, Stave], &[Drawknife, Mallet])),
    product(K::Tap, &[Billet], &[Lathe, Chisel]),
    product(K::Bowl, &[Billet], &[Lathe]),
    bent(product(K::Sieve, &[Board], &[Drawknife, Mallet])),
    seasoned(product(
        K::OilPress,
        &[Board, Billet],
        &[Saw, Lathe, Mallet],
    )),
    seasoned(product(K::SmallBox, &[Board], &[Saw, Chisel, Mallet])),
    product(K::Clogs, &[Billet], &[Axe, Chisel]),
    // Furniture (PR 6): joinery of seasoned boards and legs; the Chisel
    // decides its design, the Saw its size (`OPTIONS`).
    seasoned(product(K::Table, &[Board, Billet], &[Saw, Chisel, Mallet])),
    seasoned(product(
        K::Chair,
        &[Board, Shaft],
        &[Saw, Drawknife, Chisel, Mallet],
    )),
    seasoned(product(K::Bench, &[Board, Billet], &[Saw, Chisel, Mallet])),
    seasoned(product(K::Bed, &[Board, Billet], &[Saw, Chisel, Mallet])),
    seasoned(product(K::Chest, &[Board, Board], &[Saw, Chisel, Mallet])),
    seasoned(product(
        K::Wardrobe,
        &[Board, Board, Billet],
        &[Saw, Chisel, Mallet],
    )),
    seasoned(product(
        K::GamesTable,
        &[Board, Billet],
        &[Saw, Chisel, Mallet],
    )),
    // A barrel's staves bent over a fire, as a cask's; the Mallet decides
    // whether it is topped.
    bent(product(
        K::StandingBarrel,
        &[Stave, Stave],
        &[Drawknife, Mallet],
    )),
    product(K::Crates, &[Board], &[Saw, Mallet]),
    // Turned candlesticks.
    product(K::Candles, &[Billet], &[Lathe, Chisel]),
    seasoned(product(K::CaskRack, &[Board, Billet], &[Saw, Axe, Mallet])),
    seasoned(product(
        K::BottleRack,
        &[Board, Shaft],
        &[Saw, Chisel, Mallet],
    )),
    seasoned(product(
        K::BarCounter,
        &[Board, Board],
        &[Saw, Chisel, Mallet],
    )),
    seasoned(product(
        K::Workbench,
        &[Board, Board, Billet],
        &[Saw, Axe, Chisel, Mallet],
    )),
    seasoned(product(
        K::AlchemyBench,
        &[Board, Billet],
        &[Saw, Chisel, Mallet],
    )),
    // Wooden blunt weapons (PR 8), made wholly of wood (`blunt_in_wood`):
    // clubs hewn and carved, staves hewn and shaved from riven staves,
    // sticks turned, mallets' and mauls' heads hewn and joined to a shaved
    // haft, flails' sticks shaved and joined.
    product(K::Club, &[Billet], &[Axe, Chisel]),
    product(K::Staff, &[Stave], &[Axe, Drawknife]),
    product(K::FightingStick, &[Billet], &[Lathe, Chisel]),
    product(
        K::Hammer,
        &[Billet, Stave],
        &[Axe, Drawknife, Chisel, Mallet],
    ),
    product(K::Flail, &[Stave, Stave], &[Drawknife, Chisel, Mallet]),
    // Wooden shields (PR 9): boards sawn, glued edge to edge or laminated
    // by Joinery, or carved from one piece, and the grip shaped; made wholly
    // of wood (`shield_in_wood`).
    seasoned(product(K::Shield, &[Board, Board], &[Saw, Chisel, Mallet])),
    // Traps (traps plan PR 10): a deadfall's log hewn and its prop and
    // trigger stick carved and joined; a pressure plate's board sawn and its
    // catch carved (`trap::TrapPiece::made_by`).
    product(K::Trap, &[Billet, Shaft], &[Axe, Chisel, Mallet]),
    product(K::TrapTrigger, &[Board], &[Saw, Chisel]),
];

impl Product {
    /// The product of that kind, if Woodwork makes it.
    pub fn of(kind: ItemKind) -> Option<&'static Product> {
        PRODUCTS.iter().find(|product| product.kind == kind)
    }

    /// Better from riven wood (owner: bows, hafts, shafts and casks): those
    /// made from Staves or Shafts.
    pub fn wants_riven(&self) -> bool {
        (self.parts.iter()).any(|&part| matches!(part, Stave | Shaft))
    }

    /// The material it is made of from `wood`: the wood itself, but clogs
    /// carved whole are of plain Wood (footwear's material, its uppers'
    /// choices), and blunt weapons are rolled in `BLUNT_ROLL_WOOD`.
    pub fn made_of(&self, wood: Material) -> Material {
        match self.kind {
            K::Clogs => Material::Wood,
            // Rolled in oak, then made of the wood itself (`blunt_in_wood`).
            _ if self.kind.blunt_family().is_some() => BLUNT_ROLL_WOOD,
            // Rolled in linden, then rolled again wooden (`shield_in_wood`).
            K::Shield => SHIELD_ROLL_WOOD,
            _ => wood,
        }
    }

    /// Ammunition or darts whose points a fire hardens (the Mallet's step at
    /// a fire).
    pub fn hardens(&self) -> bool {
        matches!(
            self.kind,
            K::Arrow | K::CrossbowBolt | K::BlowgunDart | K::SpearThrowerDart
        )
    }
}
