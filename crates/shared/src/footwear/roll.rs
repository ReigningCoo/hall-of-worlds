//! Rolling a pair of footwear, each choice from what the ones before allow, so nothing
//! is thrown away.

use super::finish::{contrast, contrasts, decorations, dyes, tops, unders};
use super::holding::fastenings;
use super::materials::{sole_of, uppers};
use super::tables::{builds, heels, heights, may_be_backless, toes};
use super::{
    BROAD, Decoration, FootwearAsk, FootwearForm, FootwearOption, FootwearPiece, LONG_POINT, Toe,
};
use crate::item::Quality;
use crate::item_form::keep_only;
use crate::rng::Rng;

/// A number from `least` to `most`, both included.
fn between(rng: &mut Rng, (least, most): (u8, u8)) -> u8 {
    rng.range_u64(least as u64, most as u64 + 1) as u8
}

fn between_wide(rng: &mut Rng, (least, most): (u16, u16)) -> u16 {
    rng.range_u64(least as u64, most as u64 + 1) as u16
}

/// Rolls a pair of footwear of this kind. Jewels only come at Rare and better.
pub fn roll(rng: &mut Rng, piece: FootwearPiece, quality: Quality) -> FootwearForm {
    roll_to(rng, piece, quality, &FootwearAsk::NONE).expect("nothing asked is always kept")
}

/// Picks from `options` keeping to `wanted` (`item_form::keep_only`: the same
/// numbers drawn as from the whole list), or says which option couldn't be.
fn pick<T: Copy + PartialEq>(
    rng: &mut Rng,
    options: &[(T, u64)],
    wanted: Option<T>,
    option: FootwearOption,
) -> Result<T, FootwearOption> {
    let mut options = options.to_vec();
    match keep_only(&mut options, wanted) {
        true => Ok(rng.pick_weighted(&options)),
        false => Err(option),
    }
}

/// Rolls a pair as `roll` does, keeping to what `ask` asks (leatherwork plan
/// PR 4: the tools' options), or naming the first option the choices before
/// it left out.
pub fn roll_to(
    rng: &mut Rng,
    piece: FootwearPiece,
    quality: Quality,
    ask: &FootwearAsk,
) -> Result<FootwearForm, FootwearOption> {
    use FootwearOption as O;
    let build = pick(rng, builds(piece), ask.build, O::Build)?;
    let height = pick(rng, heights(piece, build), ask.height, O::Height)?;
    let shaft = between_wide(rng, height.shaft());
    let toe = pick(rng, toes(piece, build, height), ask.toe, O::Toe)?;
    let point = match toe {
        Toe::LongPoint => between(rng, LONG_POINT),
        _ => 0,
    };
    let width = match toe {
        Toe::Broad => between(rng, BROAD),
        _ => 100,
    };
    let heel = pick(rng, heels(piece, build, height, toe), ask.heel, O::Heel)?;
    let heel_mm = between(rng, heel.millimetres());
    let backless = may_be_backless(piece, build) && rng.range_u64(0, 2) == 0;
    let fastening = pick(
        rng,
        fastenings(piece, build, height, toe),
        ask.fastening,
        O::Fastening,
    )?;
    let top = rng.pick_weighted(&tops(piece, build, height, toe, fastening));
    let upper = rng.pick_weighted(uppers(piece, build, toe, fastening));
    let mut choices = decorations(build, toe, fastening, top, upper);
    if quality < Quality::Rare {
        for (decoration, weight) in &mut choices {
            if *decoration == Decoration::Jewels {
                *weight = 0;
            }
        }
    }
    // Every list keeps something besides jewels, so this is never empty.
    let decoration = pick(rng, &choices, ask.decoration, O::Decoration)?;
    let under = rng.pick_weighted(unders(piece, build, height, toe));
    let dye = rng.pick_weighted(dyes(upper));
    let (may, must) = contrast(piece, fastening, top, decoration, upper);
    let contrast =
        (must || (may && rng.range_u64(0, 6) == 0)).then(|| rng.pick_weighted(&contrasts(dye)));
    Ok(FootwearForm {
        piece,
        build,
        height,
        shaft,
        toe,
        point,
        width,
        heel,
        heel_mm,
        backless,
        fastening,
        top,
        decoration,
        under,
        upper,
        sole: sole_of(build, upper),
        dye,
        contrast,
    })
}
