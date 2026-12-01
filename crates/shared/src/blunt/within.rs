//! Rolling one row within a request's limits: lengths cut to what fits, and
//! the head (or a stick's length) cut to what may be lifted, rather than
//! rolled again.

use super::properties::{head_materials, roll_properties};
use super::table::Row;
use super::{BluntForm, Build, CELL_LENGTH, Span, carried};
use crate::creature::Size;
use crate::item::{MAX_SHAPE_SIDE, Quality, Shape};
use crate::item_form::Limits;
use crate::material::Material;
use crate::rng::Rng;

/// The lengths carried at its ordinary size that keep a weapon scaled to
/// `size` within limits. `None` if none do.
fn lengths_within(limits: &Limits, size: Size) -> Option<Span> {
    let long_at = |cells: u8| Shape::rectangle(1, cells).scaled(size).height;
    let longest = match limits.fits {
        Some((one, other)) => {
            let room = one.max(other);
            (1..=MAX_SHAPE_SIDE)
                .rev()
                .find(|&cells| long_at(cells) <= room)?
        }
        None => MAX_SHAPE_SIDE,
    };
    let shortest = match limits.at_least_long {
        Some(least) => (1..=MAX_SHAPE_SIDE).find(|&cells| long_at(cells) >= least)?,
        None => 1,
    };
    let cell = CELL_LENGTH as u16;
    let from = match shortest {
        1 => 0,
        _ => shortest as u16 * cell - cell / 2,
    };
    let to = match longest {
        MAX_SHAPE_SIDE => u16::MAX,
        _ => longest as u16 * cell + cell / 2,
    };
    (from < to).then_some((from, to))
}

/// The first number in a span that passes, given that all those after it pass
/// too, or the span's end if none do.
fn first_passing(span: Span, passes: impl Fn(u16) -> bool) -> u16 {
    let (mut low, mut high) = span;
    while low < high {
        let middle = low + (high - low) / 2;
        if passes(middle) {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    low
}

/// The part of `span` where `length` (never shorter for a larger number)
/// falls within `lengths`.
fn by_length(span: Span, lengths: Span, length: impl Fn(u16) -> u16) -> Option<Span> {
    let from = first_passing(span, |at| length(at) >= lengths.0);
    let to = first_passing(span, |at| length(at) >= lengths.1);
    (from < to).then_some((from, to))
}

/// The part of `span` that keeps the weight within limits: longer is never lighter.
fn by_weight(span: Span, limits: &Limits, grams: impl Fn(u16) -> u32) -> Option<Span> {
    let from = match limits.least_grams {
        Some(least) => first_passing(span, |at| grams(at) >= least),
        None => span.0,
    };
    let to = match limits.most_grams {
        Some(most) => first_passing(span, |at| grams(at) > most),
        None => span.1,
    };
    (from < to).then_some((from, to))
}

fn lightest(listed: &[(Material, u64)]) -> Option<Material> {
    (listed.iter().map(|&(material, _)| material)).min_by_key(|material| material.density())
}

/// One row within limits, at a size. `None` if nothing it makes fits them.
pub(super) fn roll_row_within(
    rng: &mut Rng,
    row: &Row,
    quality: Quality,
    limits: &Limits,
    size: Size,
) -> Option<BluntForm> {
    let lengths = lengths_within(limits, size)?;
    // A stick's own length is what varies; anything else's head.
    let by_handle = row.build == Build::Shaft;
    let reach = |head: u16, handle: u16| carried(row.build, head, handle, 2);
    let places: Vec<((Span, Span), u64)> = (row.places())
        .filter_map(|(head, handle)| {
            // Long enough with the longest head, not too long with the shortest.
            let from = first_passing(handle, |at| reach(head.1 - 1, at) >= lengths.0);
            let to = first_passing(handle, |at| reach(head.0, at) >= lengths.1);
            (from < to).then_some(((head, (from, to)), 1))
        })
        .collect();
    if places.is_empty() {
        return None;
    }
    let (head, handle) = rng.pick_weighted(&places);
    let (head, handle) = match by_handle {
        true => (head, handle),
        false => {
            let handle = rng.range_u64(handle.0 as u64, handle.1 as u64) as u16;
            (
                by_length(head, lengths, |at| reach(at, handle))?,
                (handle, handle + 1),
            )
        }
    };
    let mut form = roll_properties(rng, row, quality, head.0, handle.0, limits.metal)?;
    let varied = |form: &BluntForm, at: u16| {
        let mut longer = *form;
        match by_handle {
            true => longer.handle = at,
            false => longer.head = at,
        }
        longer.grams_at(size)
    };
    let span = if by_handle { handle } else { head };
    let span = by_weight(span, limits, |at| varied(&form, at)).or_else(|| {
        form.head_material = limits.metal.or(lightest(&head_materials(row, None)))?;
        if row.head_materials.is_empty() || by_handle {
            form.haft_material = form.head_material;
        } else {
            form.haft_material = lightest(row.haft_materials)?;
        }
        by_weight(span, limits, |at| varied(&form, at))
    })?;
    let at = rng.range_u64(span.0 as u64, span.1 as u64) as u16;
    match by_handle {
        true => form.handle = at,
        false => form.head = at,
    }
    limits
        .allows(form.shape().scaled(size), form.grams_at(size))
        .then_some(form)
}
