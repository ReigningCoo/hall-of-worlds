//! What both sides check of a smithing process (smithing plan PR 2): hot
//! steps only at a lit forge (a campfire is too cool), adamantine only at an
//! always-lit one, the metal's least tool quality, the Small Anvil's limit,
//! cold-hardening metals cracking when overworked, and each blank's route:
//! the steps it must have, those it may, the quench before the hilt.

use super::{Blank, Hardening, SMALL_ANVIL_GRAMS, Step, cracks_at, hardening, work_needs};
use crate::craft::Quench;
use crate::item::Quality;
use crate::material::Material;

/// One step as worked: its step, the least quality of its tools, and whether
/// its anvil is the carried Small Anvil rather than a Forge's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmithStep {
    pub step: Step,
    pub quality: Option<Quality>,
    pub small_anvil: bool,
}

/// The heat where the work is done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ForgeHeat {
    /// At a Forge (a real one, or a town's).
    pub forge: bool,
    /// It is lit.
    pub lit: bool,
    /// It is always lit (castles' and forts'): adamantine's heat.
    pub always_lit: bool,
}

/// Why a smithing process can't go ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmithRefused {
    /// No steps.
    NoSteps,
    /// Smithing doesn't make that kind (or that construction).
    NotMade,
    /// The draft asks for what can't be.
    DraftUnfit,
    /// Not an ingot of a metal.
    NotIngot,
    /// Dragon scales make only scale armour's scales.
    OnlyScales,
    /// A tool or piece of hardware not made of this metal (`Hardware`).
    WrongMetal,
    /// Not a work piece of this draft's blank.
    WrongPiece,
    /// The blank holds less metal than what it would be finished into.
    BlankTooSmall,
    /// Too little of the stronger metal in a weld
    /// (`LEAST_STRONGER_PERCENT`).
    TooLittleStronger,
    /// The route lacks a step it must have.
    MissingStep(Step),
    /// A step that has no place in this process.
    StepNotHere(Step),
    /// A hot step away from a lit forge.
    NeedsForge(Step),
    /// Adamantine, only at an always-lit forge.
    NeedsAlwaysLit,
    /// A tool poorer than the metal asks (mithril Rare, adamantine Epic).
    ToolTooPoor(Step),
    /// More metal than the Small Anvil works.
    TooBigForSmallAnvil,
    /// Hardening a metal the quench doesn't harden.
    CannotHarden,
    /// Harden without a liquid, or a liquid without Harden.
    Quench,
    /// The hilt or fittings before the quench (owner: quench, then hilt).
    FitBeforeHarden,
    /// Overworked cold: the step at this place cracks it.
    Cracks(usize),
}

/// The step kinds of a row.
pub fn steps_of(steps: &[SmithStep]) -> Vec<Step> {
    steps.iter().map(|step| step.step).collect()
}

/// The rules every process keeps, working `grams` of `metal`.
pub fn check_work(
    steps: &[SmithStep],
    metal: Material,
    grams: u32,
    heat: ForgeHeat,
) -> Result<(), SmithRefused> {
    if steps.is_empty() {
        return Err(SmithRefused::NoSteps);
    }
    let needs = work_needs(metal).ok_or(SmithRefused::NotIngot)?;
    for worked in steps {
        if worked.step.is_hot() && !(heat.forge && heat.lit) {
            return Err(SmithRefused::NeedsForge(worked.step));
        }
        if worked.step.is_hot() && needs.always_lit && !heat.always_lit {
            return Err(SmithRefused::NeedsAlwaysLit);
        }
        let quality = worked.quality.unwrap_or(Quality::Common);
        if needs.tools.is_some_and(|least| quality < least) {
            return Err(SmithRefused::ToolTooPoor(worked.step));
        }
        let anvil = matches!(worked.step, Step::Forge | Step::Weld);
        if anvil && worked.small_anvil && grams > SMALL_ANVIL_GRAMS {
            return Err(SmithRefused::TooBigForSmallAnvil);
        }
    }
    match cracks_at(metal, &steps_of(steps)) {
        Some(at) => Err(SmithRefused::Cracks(at)),
        None => Ok(()),
    }
}

/// The first process's route: `blank`'s shaping steps (or its other way),
/// and nothing else.
pub fn check_shaping(blank: Blank, steps: &[Step]) -> Result<(), SmithRefused> {
    let route = blank.route();
    let has_all = |wanted: &[Step]| wanted.iter().all(|step| steps.contains(step));
    let ways = [route.shape, route.shape_or];
    if !ways.iter().any(|way| !way.is_empty() && has_all(way)) {
        let missing = route.shape.iter().find(|step| !steps.contains(step));
        return Err(SmithRefused::MissingStep(
            *missing.unwrap_or(&route.shape[0]),
        ));
    }
    match (steps.iter()).find(|step| !route.shape.contains(step) && !route.shape_or.contains(step))
    {
        Some(&stray) => Err(SmithRefused::StepNotHere(stray)),
        None => Ok(()),
    }
}

/// The second process's route: `blank`'s finishing steps and those it may
/// have, Harden only on a metal the quench hardens and only with a liquid,
/// and Fit after Harden.
pub fn check_finishing(
    blank: Blank,
    metal: Material,
    steps: &[Step],
    quench: Option<&Quench>,
) -> Result<(), SmithRefused> {
    let route = blank.route();
    if let Some(&missing) = route.finish.iter().find(|step| !steps.contains(step)) {
        return Err(SmithRefused::MissingStep(missing));
    }
    let allowed = |step: &Step| route.finish.contains(step) || route.finish_may.contains(step);
    if let Some(&stray) = steps.iter().find(|step| !allowed(step)) {
        return Err(SmithRefused::StepNotHere(stray));
    }
    let harden = steps.iter().position(|&step| step == Step::Harden);
    if harden.is_some() && hardening(metal) != Hardening::Quench {
        return Err(SmithRefused::CannotHarden);
    }
    if harden.is_some() != quench.is_some() {
        return Err(SmithRefused::Quench);
    }
    let fit = steps.iter().position(|&step| step == Step::Fit);
    match (harden, fit) {
        (Some(harden), Some(fit)) if fit < harden => Err(SmithRefused::FitBeforeHarden),
        _ => Ok(()),
    }
}
