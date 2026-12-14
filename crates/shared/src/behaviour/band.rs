//! Bands: the groups mobs belong to. A wild pack or herd is one band; on a
//! site, each race is one band (on every level). A band rolls one of its race's
//! variants (`BandVariant`), each with its own allies, rivals and enemies, from
//! its number, so nothing about it is saved. A placed variant (bandits, hedge
//! mages, outlaws: Bestiary plan PR 3) is never rolled by chance: only a band
//! made for it (`Band::placed`, `placed.rs`) has it. A family within a band is
//! a hive.

use serde::{Deserialize, Serialize};

use super::Temper;
use crate::creature::CreatureKind;
use crate::grimoire::MagicStyle;
use crate::rng::Seed;

/// A band, by a number of its own (a hash): members share it.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Band(pub u64);

impl Band {
    /// The band of every `kind` on the site with this seed, whichever level.
    pub fn of_site(seed: Seed, kind: CreatureKind) -> Self {
        Band(seed.derive("band").derive(&format!("{kind:?}")).value())
    }
}

/// A family within a band: a hive (a queen and her castes, `Caste`); later
/// perhaps the more intelligent races' households.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct Family(pub u64);

/// Someone as the behaviour rules see them: their race and band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    pub kind: CreatureKind,
    pub band: Band,
}

/// One kind of band a race can have, rolled per band by `weight`, with how it
/// takes to other races: those listed in none are `Relation::Neutral`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BandVariant {
    /// Its id for good: lower case, digits and `_`.
    pub key: String,
    /// How often it is rolled among its race's variants (none for a placed one).
    #[serde(default)]
    pub weight: u32,
    /// Never rolled by chance: only bands placed for it have it
    /// (`Band::placed`), as the lairs' and natives' rows name it.
    #[serde(default)]
    pub placed: bool,
    /// Its own temper towards strangers, over its race's (bandits: Hostile).
    #[serde(default)]
    pub temper: Option<Temper>,
    /// Every member casts, in this style (hedge mages: Generalist).
    #[serde(default)]
    pub magic: Option<MagicStyle>,
    /// Its own alignment leaning, over its race's (bandits lean evil).
    #[serde(default)]
    pub leaning: Option<i16>,
    #[serde(default)]
    pub allies: Vec<CreatureKind>,
    #[serde(default)]
    pub rivals: Vec<CreatureKind>,
    #[serde(default)]
    pub enemies: Vec<CreatureKind>,
}

impl BandVariant {
    /// A race's only variant when its data lists none.
    pub fn common() -> Self {
        BandVariant {
            key: "common".into(),
            weight: 1,
            placed: false,
            temper: None,
            magic: None,
            leaning: None,
            allies: Vec::new(),
            rivals: Vec::new(),
            enemies: Vec::new(),
        }
    }

    /// The variant a band has among these: a placed band's own (`placed`),
    /// else one rolled by weight among those not placed (none: `None`).
    pub fn rolled(variants: &[BandVariant], band: Band) -> Option<&BandVariant> {
        if let Some(placed) = band.placed_variant(variants) {
            return Some(placed);
        }
        let chance = || variants.iter().filter(|v| !v.placed);
        let total: u64 = chance().map(|v| u64::from(v.weight)).sum();
        let mut left = Seed::new(band.0).derive("variant").value() % total.max(1);
        chance().find(|variant| {
            let here = left < u64::from(variant.weight);
            left = left.saturating_sub(u64::from(variant.weight));
            here
        })
    }
}
