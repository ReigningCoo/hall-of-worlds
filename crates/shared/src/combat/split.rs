//! Damage types: every blow cuts, stabs or strikes blunt, and each weapon has a
//! split of how it is used, worked out from what its blade is like (weapon
//! damage and armour plan PR 1, owner 2026-11-29).

use crate::blade::{
    Back, BladeForm, BladeWidth, Build, Curve, Edges, Family, Point, SidePart, Top,
};
use crate::blunt::BluntForm;

/// The three ways a blow does harm, which armour stops differently.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum DamageType {
    Cut,
    Stab,
    Blunt,
}

impl DamageType {
    pub const ALL: [Self; 3] = [Self::Cut, Self::Stab, Self::Blunt];
}

/// How a weapon's blows are shared between the damage types, per mille, always
/// adding to 1000. The ways a weapon is not made for (the flat of a sword, the
/// butt of an axe or a spear) get low numbers; a fist is all blunt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Split {
    pub cut: u16,
    pub stab: u16,
    pub blunt: u16,
}

/// What the blunt ways of using a weapon add: none for knives and daggers, the
/// flat or the pommel of a sword, the butt of a spear or a polearm, the poll
/// and haft of an axe. First guesses.
fn blunt_way(family: Family) -> u64 {
    match family {
        Family::Knife | Family::Dagger => 0,
        Family::ShortSword | Family::Sword | Family::LongSword => 100,
        Family::Spear | Family::Polearm => 150,
        Family::Axe => 250,
    }
}

/// Of a blade along the handle, how much of what is not blunt is stabbing, per
/// mille: daggers mostly, swords a third, spears only. First guesses.
fn stab_share(family: Family) -> u64 {
    match family {
        Family::Knife | Family::ShortSword => 400,
        Family::Dagger => 600,
        Family::Sword | Family::LongSword => 334,
        Family::Axe | Family::Polearm => 250,
        Family::Spear => 1000,
    }
}

impl Split {
    /// All blunt: fists, kicks, and anything that is no blade.
    pub const BLUNT: Self = Self::new(0, 0, 1000);

    /// A split from its three shares, which must add to 1000.
    pub const fn new(cut: u16, stab: u16, blunt: u16) -> Self {
        assert!(cut as u32 + stab as u32 + blunt as u32 == 1000);
        Self { cut, stab, blunt }
    }

    /// One type's share, per mille.
    pub fn of_type(&self, kind: DamageType) -> u16 {
        match kind {
            DamageType::Cut => self.cut,
            DamageType::Stab => self.stab,
            DamageType::Blunt => self.blunt,
        }
    }

    /// The type with the largest share (ties to the first in `DamageType::ALL`):
    /// how a blow that landed nowhere, kept off by a shield, harmed it.
    pub fn main(&self) -> DamageType {
        let mut main = DamageType::ALL[0];
        for kind in DamageType::ALL {
            if self.of_type(kind) > self.of_type(main) {
                main = kind;
            }
        }
        main
    }

    /// How a blade is used, from what it is like: a blade along the handle by
    /// its family, its point, edges, curve and width; a head at the side by its
    /// parts (axe blades and hooks cut, spikes and beaks stab, hammers strike).
    pub fn of(form: &BladeForm) -> Self {
        let blunt = blunt_way(form.family);
        match form.build {
            Build::Along => {
                let rest = 1000 - blunt;
                let stab = rest * along_stab(form) / 1000;
                Self::weighed(rest - stab, stab, blunt)
            }
            Build::Side => {
                let (cut, stab, parts_blunt) = side_parts(form);
                Self::weighed(cut, stab, blunt + parts_blunt)
            }
        }
    }

    /// How a blunt weapon is used, from its head's parts
    /// (`BluntForm::shares`): rigid heads never cut more than 10%, a lash may.
    pub fn of_blunt(form: &BluntForm) -> Self {
        let shares = form.shares();
        Self::new(shares.cut, shares.stab, shares.blunt)
    }

    /// Weights made into shares adding to 1000, what rounding leaves going to
    /// the largest.
    fn weighed(cut: u64, stab: u64, blunt: u64) -> Self {
        let total = cut + stab + blunt;
        if total == 0 {
            return Self::BLUNT;
        }
        let mut shares = [cut, stab, blunt].map(|weight| weight * 1000 / total);
        let left = 1000 - shares.iter().sum::<u64>();
        let largest = (0..3).max_by_key(|&i| (shares[i], 3 - i)).unwrap_or(0);
        shares[largest] += left;
        Self::new(shares[0] as u16, shares[1] as u16, shares[2] as u16)
    }
}

/// Of a blade along the handle, how much of what is not blunt is stabbing, per
/// mille: all for a point with no edge, none for a blade with no point, less
/// the more it curves, more when it is narrow.
fn along_stab(form: &BladeForm) -> u64 {
    if form.edges == Edges::PointOnly {
        return 1000;
    }
    let mut stab = match form.point {
        Point::None | Point::Rounded => return 0,
        Point::Hooked => 100,
        _ => stab_share(form.family),
    };
    stab = match form.curve {
        Curve::Slight => stab * 3 / 4,
        Curve::Strong | Curve::Inward => stab / 2,
        _ => stab,
    };
    if form.width == BladeWidth::Narrow {
        stab = (stab * 3 / 2).min(900);
    }
    stab
}

/// What a head at the side's parts add, as (cut, stab, blunt) weights. First
/// guesses.
fn side_parts(form: &BladeForm) -> (u64, u64, u64) {
    let (mut cut, mut stab, mut blunt) = (0, 0, 0);
    for side in form.sides {
        match side {
            SidePart::AxeBlade => cut += 750,
            SidePart::Hook => cut += 500,
            SidePart::Spike => stab += 300,
            SidePart::Beak => stab += 400,
            SidePart::Lug => blunt += 50,
            SidePart::None => {}
        }
    }
    match form.top {
        Top::Spike | Top::Blade => stab += 400,
        Top::None => {}
    }
    match form.back {
        Back::Spike => stab += 200,
        Back::Hammer => blunt += 400,
        Back::Pipe => blunt += 100,
        Back::None => {}
    }
    (cut, stab, blunt)
}
