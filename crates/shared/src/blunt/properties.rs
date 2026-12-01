//! Rolling everything about a blunt weapon but its lengths, from its row, in
//! a fixed order: they take rolls in turn from one generator, so reordering
//! them changes every weapon. A part that doesn't apply to the build or head
//! is never rolled.

use super::table::Row;
use super::{
    Back, BluntForm, Build, Decoration, Face, Fittings, Head, Hidden, Join, Section, Span, Taper,
    Top,
};
use crate::blade::Hands;
use crate::item::Quality;
use crate::material::{Category, Material};
use crate::rng::Rng;

/// Picks by the usual weights among what the row allows. A row may allow only
/// things usually never seen, which then count equally.
pub(super) fn pick<T: Copy + PartialEq>(rng: &mut Rng, allowed: &[T], usual: &[(T, u64)]) -> T {
    let open = |option: &T| allowed.is_empty() || allowed.contains(option);
    let options: Vec<(T, u64)> = (usual.iter().copied())
        .filter(|(option, weight)| *weight > 0 && open(option))
        .collect();
    if options.is_empty() {
        let only: Vec<(T, u64)> = allowed.iter().map(|option| (*option, 1)).collect();
        rng.pick_weighted(&only)
    } else {
        rng.pick_weighted(&options)
    }
}

fn equally<T: Copy>(rng: &mut Rng, options: &[T]) -> T {
    let weighted: Vec<(T, u64)> = options.iter().map(|&option| (option, 1)).collect();
    rng.pick_weighted(&weighted)
}

fn in_span(rng: &mut Rng, span: Span) -> u16 {
    rng.range_u64(span.0 as u64, span.1.max(span.0 + 1) as u64) as u16
}

/// The materials a row's head may be made of, by how often, `metal` only if
/// asked for (empty if the row has none of it).
pub(super) fn head_materials(row: &Row, metal: Option<Material>) -> Vec<(Material, u64)> {
    (row.heads_of().iter().copied())
        .filter(|&(material, _)| metal.is_none_or(|metal| metal == material))
        .collect()
}

/// Everything rolled from a row at these lengths. `None` if its head can't be
/// made of `metal`.
pub(super) fn roll_properties(
    rng: &mut Rng,
    row: &Row,
    quality: Quality,
    head: u16,
    handle: u16,
    metal: Option<Material>,
) -> Option<BluntForm> {
    let heads = head_materials(row, metal);
    if heads.is_empty() {
        return None;
    }
    let build = row.build;
    let head_kind = equally(rng, row.heads);
    let face = match head_kind {
        Head::Face => pick(
            rng,
            row.face,
            &[(Face::Flat, 50), (Face::Crowned, 30), (Face::Split, 20)],
        ),
        _ => Face::None,
    };
    let flanges = match head_kind {
        Head::Flanged => pick(
            rng,
            row.flanges,
            &[(4, 5), (5, 5), (6, 40), (7, 20), (8, 30)],
        ),
        _ => 0,
    };
    let can_spike = matches!(
        head_kind,
        Head::Knob
            | Head::Thickened
            | Head::Crook
            | Head::Weight
            | Head::Bar
            | Head::Wraps
            | Head::Lash
    );
    let spikes = can_spike && pick(rng, row.spikes, &[(false, 80), (true, 20)]);
    let top = match build {
        Build::Top | Build::Side => pick(
            rng,
            row.top,
            &[(Top::None, 70), (Top::ShortSpike, 20), (Top::LongSpike, 10)],
        ),
        _ => Top::None,
    };
    let back = match build {
        Build::Side => pick(
            rng,
            row.back,
            &[(Back::None, 30), (Back::Beak, 35), (Back::Spike, 35)],
        ),
        _ => Back::None,
    };
    let section = match build {
        Build::Cord | Build::Lash | Build::Hand => Section::Round,
        _ => pick(
            rng,
            row.section,
            &[
                (Section::Round, 70),
                (Section::Octagonal, 15),
                (Section::Hexagonal, 10),
                (Section::Square, 5),
            ],
        ),
    };
    let taper = match build {
        Build::Shaft => pick(
            rng,
            row.taper,
            &[(Taper::None, 60), (Taper::ToTip, 25), (Taper::ToEnds, 15)],
        ),
        _ => Taper::None,
    };
    let sections = match (build, head_kind) {
        (_, Head::Rods) => pick(rng, row.sections, &[(7, 40), (9, 40), (13, 20)]),
        (Build::Joined, Head::Stick) => pick(rng, row.sections, &[(2, 85), (3, 15)]),
        _ => 1,
    };
    let tails = match (build, head_kind) {
        (Build::Joined, Head::Stick) | (_, Head::Rods) => 1,
        (Build::Joined, _) => pick(rng, row.tails, &[(1, 80), (2, 15), (3, 5)]),
        (Build::Cord, _) => pick(rng, row.tails, &[(1, 50), (2, 50)]),
        (Build::Lash, _) => pick(rng, row.tails, &[(1, 85), (3, 5), (9, 10)]),
        _ => 1,
    };
    let hands = pick(rng, row.hands, &usual_hands(build, head, handle));
    let mut fittings = Fittings::NONE;
    for &fitting in row.must {
        fittings = fittings.with(fitting);
    }
    for &fitting in row.fittings {
        if rng.range_u64(0, 2) == 0 {
            fittings = fittings.with(fitting);
        }
    }
    let hidden = match row.hidden {
        [] => Hidden::None,
        allowed => equally(rng, allowed),
    };
    let thickness = in_span(rng, row.thickness);
    let girth = in_span(rng, row.girth);
    // One piece (a stick, a club) is all its haft's material; on the hand
    // there is no haft.
    let head_material = rng.pick_weighted(&heads);
    let one_piece = row.head_materials.is_empty() || matches!(build, Build::Shaft | Build::Hand);
    let haft_material = match one_piece {
        true => head_material,
        false => rng.pick_weighted(row.haft_materials),
    };
    let join = match (build, head_kind) {
        (_, Head::Rods) => Join::Rings,
        (Build::Cord, _) if haft_material.category() == Category::Metal => Join::Chain,
        (Build::Cord, _) => Join::Rope,
        (Build::Joined, _) => pick(
            rng,
            row.join,
            &[(Join::Chain, 50), (Join::Rope, 20), (Join::Thong, 30)],
        ),
        _ => Join::None,
    };
    let fine = quality as u64;
    let decoration = rng.pick_weighted(&[
        (Decoration::Plain, 70),
        (Decoration::Carved, 8),
        (Decoration::Tacks, 5),
        (Decoration::Inlaid, 2 + fine * 4),
        (Decoration::Engraved, 4 + fine * 5),
        (Decoration::Tasselled, 5),
        (Decoration::Blackened, 3),
    ]);
    Some(BluntForm {
        family: row.family,
        build,
        head,
        handle,
        girth,
        thickness,
        head_kind,
        face,
        flanges,
        spikes,
        top,
        back,
        section,
        taper,
        join,
        sections,
        tails,
        hands,
        fittings,
        hidden,
        head_material,
        haft_material,
        decoration,
        generic_only: false,
    })
}

/// How a weapon this long is usually held.
fn usual_hands(build: Build, head: u16, handle: u16) -> [(Hands, u64); 3] {
    let long = super::carried(build, head, handle, 2).max(match build {
        Build::Side => handle,
        _ => 0,
    });
    match long {
        _ if matches!(build, Build::Lash | Build::Hand) => {
            [(Hands::One, 1), (Hands::OneOrTwo, 0), (Hands::Two, 0)]
        }
        0..900 => [(Hands::One, 85), (Hands::OneOrTwo, 15), (Hands::Two, 0)],
        900..1500 => [(Hands::One, 20), (Hands::OneOrTwo, 50), (Hands::Two, 30)],
        _ => [(Hands::One, 0), (Hands::OneOrTwo, 10), (Hands::Two, 90)],
    }
}
