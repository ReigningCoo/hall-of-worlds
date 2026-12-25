//! `Batch`: what a process holds between steps (Alchemy plan): the doses at
//! full amount (`Mix`), what form it is, its volume in 100 ml units, the
//! alcohol and salt in it, and the salt the Alembic has left behind. Then
//! what it finishes as (`finished`), dilution coming only there.

use super::dye::DyeBatch;
use super::{Form, Mix, Product};
use crate::brewing::{KEPT_FROM, POTION_AT};
use crate::potion::Contents;

/// Millilitres of alcohol in the batch each bottle of pure alcohol takes
/// (Claude's first guess, for the owner to tune): 500 ml of 6% cider holds
/// 30 ml, enough for 3 bottles once reduced. Put back in, a bottle counts as
/// this much too (owner): distilling it again never makes more.
pub const ALCOHOL_A_BOTTLE: u32 = 10;

/// What a process holds between steps.
#[derive(Clone, Debug, Default)]
pub(super) struct Batch {
    pub mix: Mix,
    /// None until a Mortar or a stored source; liquids alone have none.
    pub form: Option<Form>,
    /// Its volume in 100 ml units: none for a Paste or an Ointment.
    pub units: u32,
    /// Millilitres of pure alcohol in it, a bottle of it put back counting
    /// as `ALCOHOL_A_BOTTLE`.
    pub alcohol: u32,
    /// 100 ml units of Salt Water in it, their salt not yet distilled out.
    pub salt: u32,
    /// Salt the Alembic has left behind, one for each unit of Salt Water.
    pub salt_made: u32,
    /// Whether its last step was an Alembic that reduced it: only then is
    /// what holds alcohol and no doses pure alcohol.
    pub distilled: bool,
    /// Pelicans it has been through, each raising the product's purity score
    /// (`circulated_quality`).
    pub circulated: u32,
    /// Dyestuffs ground with water: what is made is Dye.
    pub dye: Option<DyeBatch>,
    /// Alum Stones leached in a Retort, their Alum not yet distilled out.
    pub alum_stone: u32,
    /// Alum the Alembic has left behind (`ALUM_A_STONE` a stone).
    pub alum_made: u32,
    /// Whether Dirty Water went in (procedural liquids plan PR 3): whatever
    /// is made with a quality is Poor at best.
    pub dirty: bool,
    /// 100 ml units of Dirty Water in it.
    pub dirty_units: u32,
    /// Dirty Water alone filtered clean: it comes out as Water.
    pub clean: bool,
}

impl Batch {
    /// Whether nothing has come before: no mixture and no liquid.
    pub fn is_empty(&self) -> bool {
        self.form.is_none() && self.units == 0 && self.dye.is_none()
    }

    /// Whether it holds only Dirty Water, nothing else at all: what a Filter
    /// with no Powder makes clean.
    pub fn only_dirty_water(&self) -> bool {
        self.form.is_none()
            && self.dye.is_none()
            && self.units > 0
            && self.dirty_units == self.units
            && self.mix.is_empty()
            && self.alcohol == 0
            && self.alum_stone == 0
    }

    /// The product: with liquid in it, diluted over its units into a potion
    /// if a dose reaches `POTION_AT` (keeping those of `KEPT_FROM` or more);
    /// distilled alcohol with no doses, pure alcohol; with no liquid, the
    /// mixture as it is.
    pub fn finished(&self) -> Product {
        if let Some(dye) = &self.dye {
            return match dye.bottles(self.units) {
                0 => Product::Nothing,
                bottles if dye.ink => Product::Ink { bottles },
                bottles => Product::Dye {
                    tint: dye.tint(),
                    bottles,
                },
            };
        }
        if self.units == 0 {
            let contents = self.mix.diluted(1);
            return match (self.form, contents.is_empty()) {
                (Some(form), false) => Product::Mixture { form, contents },
                _ => Product::Nothing,
            };
        }
        if self.clean && self.mix.is_empty() && self.alcohol == 0 {
            return Product::Water {
                bottles: self.units,
            };
        }
        if self.mix.is_empty() {
            let bottles = self.units.min(self.alcohol / ALCOHOL_A_BOTTLE);
            return match self.distilled && bottles > 0 {
                true => Product::Alcohol { bottles },
                false => Product::Nothing,
            };
        }
        let diluted = self.mix.diluted(self.units);
        if !diluted.doses().iter().any(|d| d.step.abs() >= POTION_AT) {
            return Product::Nothing;
        }
        let kept = diluted.doses().iter().filter(|d| d.step.abs() >= KEPT_FROM);
        Product::Potion {
            contents: Contents::new(kept.copied()),
            bottles: self.units,
        }
    }
}
