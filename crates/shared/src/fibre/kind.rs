//! `Fibre`: every raw fibre, what it is spun into and its traits.

use serde::{Deserialize, Serialize};

use super::Ease::{self, *};
use crate::material::Material;

/// One raw fibre. Saved by its key in `StockForm::source`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Fibre {
    SheepWool,
    LlamaFleece,
    AlpacaFleece,
    /// Combed from angora goats.
    Mohair,
    /// Combed from goats' undercoat.
    Cashmere,
    /// Plucked or shorn from angora rabbits.
    Angora,
    CamelHair,
    YakHair,
    HorseHair,
    /// Retted and scutched, ready to hackle.
    Flax,
    Hemp,
    Ramie,
    /// Ginned.
    Cotton,
    /// Reeled in hot water into raw silk, or their waste carded.
    SilkCocoons,
}

/// One fibre's row: key, name, the thread it makes, its animal, spins, weaves,
/// dyes, fulls, felts, how often shops have it, fine units a kilogram.
struct Row {
    key: &'static str,
    name: &'static str,
    thread: Material,
    animal: Option<&'static str>,
    spins: Ease,
    weaves: Ease,
    dyes: Ease,
    fulls: bool,
    felts: bool,
    often: u64,
    per_kg: u64,
}

const fn row(
    key: &'static str,
    name: &'static str,
    thread: Material,
    animal: Option<&'static str>,
    (spins, weaves, dyes): (Ease, Ease, Ease),
    (fulls, felts): (bool, bool),
    (often, per_kg): (u64, u64),
) -> Row {
    Row {
        key,
        name,
        thread,
        animal,
        spins,
        weaves,
        dyes,
        fulls,
        felts,
        often,
        per_kg,
    }
}

use Material::{Cotton, Haircloth, Hemp, Linen, Ramie, Silk, Wool};

/// The research's fibres table; how often shops have each and its price are
/// Claude's first guesses, under their thread's (a kilogram of wool cloth
/// is 6 copper, of silk 60).
const ROWS: [Row; 14] = [
    row(
        "sheep_wool",
        "Sheep's Wool",
        Wool,
        Some("sheep"),
        (Easy, Easy, Easy),
        (true, true),
        (40, 2_000),
    ),
    row(
        "llama_fleece",
        "Llama Fleece",
        Wool,
        Some("llama"),
        (Easy, Easy, Easy),
        (true, true),
        (4, 2_500),
    ),
    row(
        "alpaca_fleece",
        "Alpaca Fleece",
        Wool,
        Some("alpaca"),
        (Easy, Easy, Easy),
        (true, true),
        (4, 3_000),
    ),
    row(
        "mohair",
        "Mohair",
        Wool,
        Some("goat"),
        (Easy, Easy, Exceptional),
        (false, false),
        (3, 3_500),
    ),
    row(
        "cashmere",
        "Cashmere",
        Wool,
        Some("goat"),
        (Easy, Easy, Exceptional),
        (true, true),
        (2, 5_000),
    ),
    row(
        "angora",
        "Angora Wool",
        Wool,
        Some("rabbit"),
        (Hard, Easy, Easy),
        (true, true),
        (2, 4_500),
    ),
    row(
        "camel_hair",
        "Camel Hair",
        Haircloth,
        Some("bactrian_camel"),
        (Hard, Fair, Hard),
        (false, true),
        (2, 3_000),
    ),
    row(
        "yak_hair",
        "Yak Hair",
        Haircloth,
        Some("yak"),
        (Hard, Fair, Hard),
        (false, true),
        (2, 2_500),
    ),
    row(
        "horse_hair",
        "Horsehair",
        Haircloth,
        Some("horse"),
        (Hard, Fair, Hard),
        (false, false),
        (2, 800),
    ),
    row(
        "flax",
        "Flax",
        Linen,
        None,
        (Easy, Hard, Fair),
        (false, false),
        (35, 1_500),
    ),
    row(
        "hemp",
        "Hemp",
        Hemp,
        None,
        (Hard, Fair, Hard),
        (false, false),
        (10, 800),
    ),
    row(
        "ramie",
        "Ramie",
        Ramie,
        None,
        (Hard, Hard, Easy),
        (false, false),
        (3, 1_500),
    ),
    row(
        "cotton",
        "Cotton",
        Cotton,
        None,
        (Hard, Easy, Easy),
        (false, false),
        (10, 2_000),
    ),
    row(
        "silk_cocoons",
        "Silk Cocoons",
        Silk,
        Some("silkworm"),
        (Easy, Easy, Easy),
        (false, false),
        (5, 20_000),
    ),
];

impl Fibre {
    pub const ALL: [Self; 14] = [
        Self::SheepWool,
        Self::LlamaFleece,
        Self::AlpacaFleece,
        Self::Mohair,
        Self::Cashmere,
        Self::Angora,
        Self::CamelHair,
        Self::YakHair,
        Self::HorseHair,
        Self::Flax,
        Self::Hemp,
        Self::Ramie,
        Self::Cotton,
        Self::SilkCocoons,
    ];

    fn row(self) -> &'static Row {
        &ROWS[self as usize]
    }

    /// Its key, as saved ("sheep_wool").
    pub fn key(self) -> &'static str {
        self.row().key
    }

    /// The fibre with this key, if any.
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|fibre| fibre.key() == key)
    }

    /// What it is called: "Sheep's Wool", "Flax", "Silk Cocoons".
    pub fn name(self) -> &'static str {
        self.row().name
    }

    /// The thread (and cloth) it is spun into: one of `stock::FIBRES`.
    pub fn thread(self) -> Material {
        self.row().thread
    }

    /// The kept animal it comes from, by `livestock` key; none for plants.
    pub fn animal(self) -> Option<&'static str> {
        self.row().animal
    }

    /// How readily it spins: cotton's short staple and ramie's brittleness hard.
    pub fn spins(self) -> Ease {
        self.row().spins
    }

    /// How readily it weaves: linen and ramie hard.
    pub fn weaves(self) -> Ease {
        self.row().weaves
    }

    /// How readily it takes a dye: hemp and hair poorly, mohair exceptionally.
    pub fn dyes(self) -> Ease {
        self.row().dyes
    }

    /// Whether its cloth fulls (shrinks and thickens in the Vat).
    pub fn fulls(self) -> bool {
        self.row().fulls
    }

    /// Whether it presses into felt.
    pub fn felts(self) -> bool {
        self.row().felts
    }

    /// How often shops have it, weighted among the fibres of its thread.
    pub fn often(self) -> u64 {
        self.row().often
    }

    /// What a kilogram is worth in fine units before quality (`shared::value`).
    pub fn per_kg(self) -> u64 {
        self.row().per_kg
    }

    /// Every fibre spun into `thread`, in order.
    pub fn of_thread(thread: Material) -> impl Iterator<Item = Self> {
        Self::ALL
            .into_iter()
            .filter(move |fibre| fibre.thread() == thread)
    }
}
