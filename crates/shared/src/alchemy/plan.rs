//! Working a process out (Alchemy plan): every step in order at full amount,
//! each stat held to the brewer's `stat_cap` after every Retort and Filter,
//! dilution only at the end, the chance, and the least quality. The same on
//! both sides: the client's preview and the server's result.

use super::alembic::alembic;
use super::batch::{ALCOHOL_A_BOTTLE, Batch};
use super::cupel::{cupel, filter};
use super::dye::{DYE_PURITY, DyeBatch};
use super::mortar::mortar;
use super::pelican::pelican;
use super::pelican::worked_score;
use super::retort::retort;
use super::worked_quality;
use super::{
    AlchemySkills, Apparatus, Contribution, Form, Mix, Process, Refused, Step, chance,
    least_quality, skill_steps,
};
use crate::brewing::stat_cap;
use crate::item::Quality;
use crate::potion::Contents;

/// Nothing's doses.
static NO_CONTENTS: Contents = Contents::EMPTY;

/// What a process makes, if it works.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Product {
    /// Nothing worth keeping: no dose left, or a liquid with none reaching
    /// `POTION_AT` once diluted. The ingredients are still used up.
    Nothing,
    /// A Paste or an Ointment from a Mortar last, or a Powder from a
    /// Cupel (a Filter after either keeping it).
    Mixture { form: Form, contents: Contents },
    /// A potion in `bottles` bottles, one per 100 ml, each holding `contents`.
    Potion { contents: Contents, bottles: u32 },
    /// Pure alcohol in `bottles` bottles: drinks distilled with nothing else
    /// in them (`ALCOHOL_A_BOTTLE`).
    Alcohol { bottles: u32 },
    /// Dye in `bottles` bottles (tailoring plan PR 2): dyestuffs ground with
    /// water and extracted in a Retort, not a potion.
    Dye {
        tint: crate::dye::Tint,
        bottles: u32,
    },
    /// Water in `bottles` bottles (procedural liquids plan PR 3): Dirty Water
    /// alone filtered clean, a bottle per 100 ml.
    Water { bottles: u32 },
    /// Ink in `bottles` bottles (companions' home PR 6): oak galls alone
    /// made as a dye is (`DyeBatch::ink`), for scribing spell scrolls.
    Ink { bottles: u32 },
}

impl Product {
    /// Its doses; none for nothing.
    pub fn contents(&self) -> &Contents {
        match self {
            Self::Nothing
            | Self::Alcohol { .. }
            | Self::Dye { .. }
            | Self::Water { .. }
            | Self::Ink { .. } => &NO_CONTENTS,
            Self::Mixture { contents, .. } | Self::Potion { contents, .. } => contents,
        }
    }

    /// Whether it has a quality: a mixture's or a potion's, not pure
    /// alcohol's (a liquid as plain as water) or nothing's.
    pub fn has_quality(&self) -> bool {
        matches!(
            self,
            Self::Mixture { .. } | Self::Potion { .. } | Self::Dye { .. } | Self::Ink { .. }
        )
    }
}

/// A process worked out, before the server's rolls.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    pub product: Product,
    /// In hundredths of a percent (`CERTAIN` is 100%).
    pub chance: u32,
    /// The least it can be (`least_quality`); none for nothing or pure
    /// alcohol.
    pub quality: Option<Quality>,
    /// The apparatus whose sub-skills are practised, a step each: every step
    /// but a Retort holding liquids alone.
    pub practised: Vec<Apparatus>,
    /// What each herb gave, for learning and the preview.
    pub contributions: Vec<Contribution>,
    /// Salt left behind in an Alembic, one for each 100 ml of Salt Water
    /// distilled: given with the product on success.
    pub salt: u32,
    /// Alum left behind in an Alembic, `ALUM_A_STONE` for each Alum Stone
    /// leached: given with the product on success.
    pub alum: u32,
    /// Whether Dirty Water went in: the quality, after luck too, is Poor at
    /// most (`outcome`).
    pub dirty: bool,
}

/// Works out what `process` makes.
pub fn plan(process: &Process, skills: AlchemySkills) -> Result<Planned, Refused> {
    if process.steps.is_empty() {
        return Err(Refused::Empty);
    }
    let source = process.source.as_ref();
    let mut batch = Batch {
        mix: source.map_or(Mix::default(), |stored| Mix::of(&stored.contents)),
        form: source.map(|stored| stored.form),
        ..Batch::default()
    };
    // No stat ever passes what a grinding could give it (owner).
    let cap = stat_cap(skills.brew);
    batch.mix.hold_to(cap);
    let mut extra_kinds = 0;
    let mut contributions = Vec::new();
    let mut practised = Vec::new();
    for (at, step) in process.steps.iter().enumerate() {
        match step {
            Step::Mortar { herbs, solvent } => {
                if at > 0 || source.is_some() {
                    return Err(Refused::MortarNotFirst);
                }
                let ground = mortar(herbs, *solvent, skills.brew)?;
                (batch.mix, batch.form) = (ground.mix, Some(ground.form));
                if ground.form == Form::Tincture {
                    // The pure alcohol it was ground in: 100 ml of liquid,
                    // counting as in a Retort.
                    (batch.units, batch.alcohol) = (1, ALCOHOL_A_BOTTLE);
                }
                (contributions, extra_kinds) = (ground.contributions, ground.extra_kinds);
                practised.push(Apparatus::Mortar);
            }
            Step::Grind { dyes, dirty } => {
                if at > 0 || source.is_some() {
                    return Err(Refused::MortarNotFirst);
                }
                batch.dye = Some(DyeBatch::ground(dyes)?);
                batch.dirty |= *dirty;
                practised.push(Apparatus::Mortar);
            }
            Step::Retort { liquids, solid } => {
                retort(&mut batch, liquids, *solid)?;
                batch.mix.hold_to(cap);
                if batch.form.is_some() || batch.dye.is_some() {
                    practised.push(Apparatus::Retort);
                }
            }
            Step::Alembic { fed } => {
                alembic(&mut batch, fed.as_ref())?;
                practised.push(Apparatus::Alembic);
            }
            Step::Cupel => {
                cupel(&mut batch)?;
                practised.push(Apparatus::Cupel);
            }
            Step::Filter { powder } => {
                filter(&mut batch, powder.as_ref())?;
                batch.mix.hold_to(cap);
                practised.push(Apparatus::Filter);
            }
            Step::Pelican => {
                pelican(&mut batch)?;
                practised.push(Apparatus::Pelican);
            }
        }
    }
    batch.mix.hold_to(cap);
    let product = batch.finished();
    let steps = process.steps.len() as u32;
    let chance = chance(skills.alchemy_percent(), steps, extra_kinds);
    let used: Vec<Apparatus> = process.steps.iter().map(Step::apparatus).collect();
    let old = source.is_some_and(|stored| stored.form.is_old());
    let quality = product.has_quality().then(|| {
        let purity = match product {
            Product::Dye { .. } | Product::Ink { .. } => {
                worked_score(DYE_PURITY, batch.circulated, process.at_bench)
            }
            _ => worked_quality(product.contents(), batch.circulated, process.at_bench),
        };
        let least = least_quality(purity, chance, skill_steps(steps, &used, skills), old);
        dirtied(least, batch.dirty)
    });
    Ok(Planned {
        product,
        chance,
        quality,
        practised,
        contributions,
        salt: batch.salt_made,
        alum: batch.alum_made,
        dirty: batch.dirty,
    })
}

/// A quality made with Dirty Water: Poor at most.
pub(super) fn dirtied(quality: Quality, dirty: bool) -> Quality {
    if dirty { Quality::Poor } else { quality }
}
