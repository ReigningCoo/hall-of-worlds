//! A process's steps one after another (`Process::check`): what each
//! takes and gives, and its waste (Claude's first guesses, to tune by
//! playing).

use super::dye_bath::{bath, ml_for};
use super::stage::{Stage, fibre_of, textile_of};
use super::{Grade, Prep, Process, ProcessRefused, Processed, SPINNING, Tool};
use crate::craft::sub_root;
use crate::fibre::{Ease, Fibre};
use crate::herb::Rgb;
use crate::material::Material;
use crate::skill::Skills;
use crate::stock::{Stock, StockForm};

/// Waste in percent: carding, spinning, plying, weaving, felting, fulling.
pub const CARD_WASTE: u32 = 5;
pub const SPIN_WASTE: u32 = 5;
pub const PLY_WASTE: u32 = 2;
pub const WEAVE_WASTE: u32 = 10;
pub const FELT_WASTE: u32 = 10;
pub const FULL_WASTE: u32 = 5;
/// Combing leaves this percent as tow.
pub const TOW_PERCENT: u32 = 25;

/// The inputs as one piece, and the thread colours a loom would weave.
pub(super) struct Start {
    form: StockForm,
    colours: Vec<Option<Rgb>>,
}

/// The inputs merged: all stock tailoring works, alike but for their grams
/// (and, going to a loom, their colour). A piece nothing was done to
/// (bought) is alike one whose textile says as much.
pub(super) fn merged(process: &Process) -> Result<Start, ProcessRefused> {
    if process.inputs.is_empty() {
        return Err(ProcessRefused::NoInput);
    }
    let mut forms = Vec::new();
    for (at, item) in process.inputs.iter().enumerate() {
        let form = item.stock().filter(|form| Stage::of(form).is_some());
        forms.push(form.ok_or(ProcessRefused::NotStock(at))?);
    }
    let weaving = process.steps.first().map(|step| step.tool) == Some(Tool::BandLoom);
    let key = |form: &StockForm| {
        let mut form = form.clone();
        form.grams = 0;
        let mut textile = textile_of(&form);
        if weaving {
            textile.colour = None;
        }
        form.textile = Some(textile);
        form
    };
    if forms.iter().any(|form| key(form) != key(forms[0])) {
        return Err(ProcessRefused::Mixed);
    }
    let mut colours: Vec<Option<Rgb>> = Vec::new();
    for form in &forms {
        let colour = form.textile.as_ref().and_then(|textile| textile.colour);
        if !colours.contains(&colour) {
            colours.push(colour);
        }
    }
    let mut form = forms[0].clone();
    form.grams = forms.iter().map(|form| form.grams).sum();
    Ok(Start { form, colours })
}

fn less(grams: u32, percent: u32) -> u32 {
    grams * (100 - percent) / 100
}

/// Thread's grade by Spinning, the fibre and how it was readied, a
/// Spinning Wheel a step better (owner's: finer than a Spindle; Claude's
/// first guess at the sums).
pub fn spun_grade(root: u32, fibre: Option<Fibre>, prep: Prep, wheel: bool) -> Grade {
    let ease = match fibre.map(Fibre::spins) {
        Some(Ease::Hard) => -1,
        Some(Ease::Fair) | None => 0,
        Some(Ease::Easy) => 1,
        Some(Ease::Exceptional) => 2,
    };
    let prep_bonus = match prep {
        Prep::Combed => 1,
        Prep::Carded => 0,
        Prep::Tow => return Grade::Coarse,
    };
    match root as i32 + ease + prep_bonus + i32::from(wheel) {
        score if score >= 4 => Grade::Fine,
        score if score >= 2 => Grade::Medium,
        _ => Grade::Coarse,
    }
}

/// Runs the steps on the merged inputs.
pub(super) fn run(
    process: &Process,
    start: Start,
    skills: &Skills,
) -> Result<Processed, ProcessRefused> {
    let Start {
        mut form,
        mut colours,
    } = start;
    let mut out = Processed {
        form: form.clone(),
        tow: None,
        dye_ml: 0,
        unfixed: false,
    };
    let mut vat = false;
    for step in process.steps {
        let stage = Stage::of(&form).ok_or(ProcessRefused::NoInput)?;
        let fibre = fibre_of(&form);
        let mut textile = textile_of(&form);
        let cant = ProcessRefused::CantTake(step.tool);
        match (step.tool, stage) {
            (
                Tool::Cards,
                Stage::Fibre {
                    prep: None | Some(Prep::Tow),
                },
            ) => {
                let tow = stage
                    == Stage::Fibre {
                        prep: Some(Prep::Tow),
                    };
                if process.combed && tow {
                    return Err(ProcessRefused::Combing);
                }
                let grams = less(form.grams, CARD_WASTE);
                if process.combed {
                    let mut left = form.clone();
                    left.grams = grams * TOW_PERCENT / 100;
                    left.textile = Some(super::Textile {
                        prep: Some(Prep::Tow),
                        ..textile.clone()
                    });
                    form.grams = grams - left.grams;
                    out.tow = Some(left);
                } else {
                    form.grams = grams;
                }
                // Tow carded stays tow: its short fibres spin only coarse.
                textile.prep = Some(match (process.combed, tow) {
                    (true, _) => Prep::Combed,
                    (false, true) => Prep::Tow,
                    (false, false) => Prep::Carded,
                });
            }
            (Tool::Spindle, Stage::Fibre { prep: Some(prep) }) => {
                let root = sub_root(skills, SPINNING);
                textile.grade = Some(spun_grade(root, fibre, prep, process.wheel));
                textile.prep = None;
                form.stock = Stock::Thread;
                form.source = fibre.map(|fibre| fibre.key().to_owned());
                form.grams = less(form.grams, SPIN_WASTE);
            }
            (Tool::Spindle, Stage::Thread { plied: false }) => {
                textile.plied = true;
                form.grams = less(form.grams, PLY_WASTE);
            }
            (Tool::BandLoom, Stage::Thread { .. }) => {
                process
                    .cloth
                    .check(form.material, textile.grade(), colours.len(), process.loom)?;
                textile = super::Textile {
                    colour: colours.first().copied().flatten(),
                    contrast: colours.get(1).copied().flatten(),
                    pattern: Some(process.cloth.pattern),
                    cloth: Some(process.cloth.cloth),
                    narrow: !process.loom,
                    ..Default::default()
                };
                form.stock = Stock::Cloth;
                form.weave = Some(process.cloth.weave);
                form.grams = less(form.grams, WEAVE_WASTE);
            }
            (Tool::Vat, _) if vat => return Err(cant),
            (Tool::Vat, stage) => {
                vat = true;
                if !process.heat {
                    return Err(ProcessRefused::NoHeat);
                }
                vat_bath(process, stage, fibre, &mut form, &mut textile, &mut out)?;
                // All of it one colour now, for a loom after it.
                if out.dye_ml > 0 {
                    colours = vec![textile.colour];
                }
            }
            (Tool::Shears | Tool::Needle, _) => {
                return Err(ProcessRefused::NeedsDesign(step.tool));
            }
            _ => return Err(cant),
        }
        form.textile = Some(textile);
    }
    out.form = form;
    Ok(out)
}

/// The Vat: a dye bath, or water fulling cloth or felting loose fibre.
fn vat_bath(
    process: &Process,
    stage: Stage,
    fibre: Option<Fibre>,
    form: &mut StockForm,
    textile: &mut super::Textile,
    out: &mut Processed,
) -> Result<(), ProcessRefused> {
    match (process.dyes.is_empty(), process.water) {
        (false, false) => {
            let (tint, ml) = bath(process.dyes).ok_or(ProcessRefused::Bath)?;
            let needed = ml_for(form.grams);
            if ml < needed {
                return Err(ProcessRefused::TooLittleDye);
            }
            textile.colour = Some(tint.colour);
            out.dye_ml = needed;
            out.unfixed = !tint.fixed;
            Ok(())
        }
        (true, true) => {
            let felts = fibre.is_some_and(Fibre::felts);
            let fulls = fibre.is_some_and(Fibre::fulls);
            match stage {
                Stage::Fibre {
                    prep: None | Some(Prep::Carded),
                } if felts => {
                    form.stock = Stock::Cloth;
                    form.material = Material::Felt;
                    form.weave = None;
                    textile.prep = None;
                    form.grams = less(form.grams, FELT_WASTE);
                    Ok(())
                }
                Stage::Cloth if fulls && !textile.fulled && form.material != Material::Felt => {
                    textile.fulled = true;
                    form.grams = less(form.grams, FULL_WASTE);
                    Ok(())
                }
                _ => Err(ProcessRefused::NotFulling),
            }
        }
        _ => Err(ProcessRefused::Bath),
    }
}
