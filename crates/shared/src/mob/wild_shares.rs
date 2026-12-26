//! Who may live in a wilderness block, and how likely each is: the livestock
//! table's wild forms and feral herds by biome, rarity, place and warmth;
//! the natives table's kinds (wolves, centaurs, scorpion men, birdfolk) the
//! same way, if they live on the planet (`Roster`); highland cattle's own
//! share by cold and height.

use super::natives::natives;
use super::roster::Roster;
use super::wild::Habitat;
use crate::climate::Biome;
use crate::creature::CreatureKind;
use crate::livestock::{Livestock, Place, Rarity, Warmth, Wild};

/// What a block has round it, beyond its biome: what some animals need.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Around {
    /// Water in it: the sea, shallows or a river.
    pub water: bool,
    /// A road in it, or a place's cutout: people about.
    pub people: bool,
    /// Water enough for a shoal to swim in (`Place::Water`).
    pub swim: bool,
    /// The open sea: much of it deep water (`Place::Sea`).
    pub sea: bool,
    /// A town or a World Gate not far off (`mob::Near`).
    pub settled: bool,
    /// Nothing in it but water to start on: only swimmers live there.
    pub all_water: bool,
}

/// What sort of animal one is, out there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Form {
    /// A kept animal's wild form (an aurochs is cattle in the wild).
    Wild,
    /// A kept animal gone feral.
    Feral,
    /// The natives table's kinds, and highland cattle.
    Native,
}

/// One kind that may live in a block, as what, and where in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Resident {
    pub kind: CreatureKind,
    pub form: Form,
    pub place: Place,
    /// How many grown ones go together, fewest and most.
    pub pack: (u64, u64),
    /// The placed band variant each pack is of (bandits), if any.
    pub band: Option<&'static str>,
}

/// How many grown ones of a wild form, feral herd or highland cattle go
/// together, fewest and most.
pub(super) const HERD: (u64, u64) = (1, 3);

/// A wild form's weight by its rarity: each step about twice the last.
fn rarity_weight(rarity: Rarity) -> u64 {
    match rarity {
        Rarity::Never => 0,
        Rarity::VeryRare => 1,
        Rarity::Rare => 3,
        Rarity::Uncommon => 8,
        Rarity::Common => 16,
        Rarity::VeryCommon => 32,
    }
}

/// How many times a wild form's weight is a feral herd's of the same rarity:
/// feral herds are fewer than wild ones away from people.
const WILD_TIMES_FERAL: u64 = 4;

/// The lowest ground `Place::Peaks` is, in metres above the sea.
const PEAKS_FROM: i32 = 600;

/// How well a place in a block suits, in thousandths: by height for
/// mountain animals, none without water for water birds, and so on.
fn place_fit(place: Place, land: Habitat, around: Around) -> u64 {
    // From 0 at the sea to 1000 at 1500 m and above.
    let high = (land.metres.clamp(0, 1500) * 1000 / 1500) as u64;
    match place {
        Place::Anywhere => 1000,
        Place::Mountains => 250 + 750 * high / 1000,
        Place::High => high,
        Place::ByWater => u64::from(around.water) * 500,
        Place::NearPeople => u64::from(around.people) * 500,
        Place::Cliffs => {
            let cliffs = around.water || around.people || land.metres >= 1000;
            u64::from(cliffs) * 500
        }
        Place::Water => u64::from(around.swim) * 500,
        Place::Sea => u64::from(around.sea) * 500,
        // More the higher the land, as `Mountains`.
        Place::Remote | Place::RemoteWater | Place::Peaks if around.people || around.settled => 0,
        Place::RemoteWater => u64::from(around.water) * 500,
        Place::Remote => 250 + 750 * high / 1000,
        Place::Peaks if land.metres < PEAKS_FROM => 0,
        Place::Peaks => high,
    }
}

/// Where and how often one kind lives: a wild form's, feral herd's or
/// native's.
struct Habit<'a> {
    rarity: Rarity,
    biomes: &'a [Biome],
    warmth: Warmth,
    place: Place,
}

impl Habit<'_> {
    /// Its weight on this land.
    fn weight(&self, land: Habitat, around: Around) -> u64 {
        if !self.biomes.contains(&land.biome) || !self.warmth.suits(land.celsius) {
            return 0;
        }
        // Out on the water, only what swims (`wild_den::starts_on`).
        let swimmer = matches!(self.place, Place::Water | Place::Sea);
        if around.all_water && !swimmer {
            return 0;
        }
        rarity_weight(self.rarity) * place_fit(self.place, land, around)
    }
}

/// A wild form's or feral herd's weight here (`biomes` empty for feral herds:
/// they live where the animal is kept).
fn weight(wild: &Wild, biomes: &[Biome], land: Habitat, around: Around) -> u64 {
    let biomes = if wild.biomes.is_empty() {
        biomes
    } else {
        &wild.biomes
    };
    let habit = Habit {
        rarity: wild.rarity,
        biomes,
        warmth: wild.warmth,
        place: wild.place,
    };
    habit.weight(land, around)
}

/// Who may live on this land with what weight, highland cattle's share
/// (`coo_percent`) of the whole first and the others shrunk to make room.
/// Natives only if they live on the planet (`roster`), unless that would
/// leave nobody. The weights are relative: only their shares of the sum
/// matter.
pub(super) fn shares(land: Habitat, around: Around, roster: Roster) -> Vec<(Resident, u64)> {
    let mut others: Vec<(Resident, u64)> = Vec::new();
    let mut add = |kind, form, place, pack, band, weight: u64| {
        if weight > 0 {
            let resident = Resident {
                kind,
                form,
                place,
                pack,
                band,
            };
            others.push((resident, weight));
        }
    };
    let native_rows: Vec<(CreatureKind, usize)> = (natives().iter().enumerate())
        .map(|(at, native)| (native.kind, at))
        .collect();
    let living: Vec<_> = (native_rows.iter().copied())
        .filter(|&(kind, _)| roster.has(kind))
        .collect();
    for (_, at) in living {
        let native = &natives()[at];
        let habit = Habit {
            rarity: native.rarity,
            biomes: &native.biomes,
            warmth: native.warmth,
            place: native.place,
        };
        let here = habit.weight(land, around) * native.percent / 100 * WILD_TIMES_FERAL;
        let band = native.band.as_deref();
        add(
            native.kind,
            Form::Native,
            native.place,
            native.pack,
            band,
            here,
        );
    }
    for def in Livestock::built_in().iter() {
        let Some(kind) = def.kind.filter(|&kind| kind != CreatureKind::Coo) else {
            continue;
        };
        if let Some(wild) = &def.wild {
            let here = weight(wild, &[], land, around) * WILD_TIMES_FERAL;
            add(kind, Form::Wild, wild.place, HERD, None, here);
        }
        let feral = weight(&def.feral, &def.kept, land, around);
        add(kind, Form::Feral, def.feral.place, HERD, None, feral);
    }
    // Nobody left without the planet's missing natives: all of them, then.
    if others.is_empty() && roster != Roster::EVERY {
        return shares(land, around, Roster::EVERY);
    }
    // Highland cattle don't live out on the water.
    let coo = match around.all_water {
        true => 0,
        false => coo_percent(land),
    };
    let total: u64 = others.iter().map(|&(_, weight)| weight).sum();
    if coo == 0 || total == 0 {
        return others;
    }
    let coos = Resident {
        kind: CreatureKind::Coo,
        form: Form::Native,
        place: Place::Anywhere,
        pack: HERD,
        band: None,
    };
    let rest = others
        .into_iter()
        .map(|(resident, weight)| (resident, weight * (100 - coo)));
    std::iter::once((coos, coo * total)).chain(rest).collect()
}

/// Highland cattle's share of a block's animals, in percent: none where it is
/// hot (savanna, deserts, forests too warm or wet), about 15 in low, mild
/// grassland, rising with cold and height to 40 on cold high ground.
pub(super) fn coo_percent(land: Habitat) -> u64 {
    use Biome::{BorealForest, Grassland, Tundra, Woodland};
    if !matches!(land.biome, Tundra | BorealForest | Woodland | Grassland) {
        return 0;
    }
    // Each from 0 to 1000: full cold at 0 °C and below, none from 15 °C;
    // full height from 1500 m.
    let cold = ((15 - land.celsius).clamp(0, 15) * 1000 / 15) as u64;
    let high = (land.metres.clamp(0, 1500) * 1000 / 1500) as u64;
    15 + 25 * (2 * cold + high) / 3000
}

#[cfg(test)]
mod tests;
