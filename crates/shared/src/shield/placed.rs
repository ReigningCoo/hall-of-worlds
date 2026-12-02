//! A shield set on the ground (shields plan PR 8, owner 2026-12-01): dropping
//! a held shield stands it there facing where its bearer faced, as cover in
//! that direction, a pile of its own (`ground::Load::Shield`), not in a bag.
//! A shot coming from in front of it at someone just behind it may be
//! stopped by it, by its height against theirs crouched behind it: most of
//! the time for a pavise, less for a round shield. Blows go round it.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use super::{MOST_COVER, ShieldForm};
use crate::body::Frame;
use crate::creature::{CreatureKind, Size};
use crate::facing::{Heading, UNIT};
use crate::item::{Item, Quality};
use crate::item_form::ItemForm;
use crate::spot::{CELL_SPAN, Spot};

/// How far behind a placed shield someone may stand and still be covered by
/// it, in units: a cell (Claude's first guess).
pub const SHELTER_DEPTH: i64 = CELL_SPAN;

/// How much of their height someone crouched behind a shield shows, per
/// mille: a shield this share of their height covers all it can.
pub const CROUCHED: i64 = 600;

/// How long setting a shield down or taking one up takes, in action ticks:
/// 2 s (owner, 2026-12-01), whoever does it.
pub const PLACING_TICKS: u64 = 2 * crate::energy::ACTION_TICKS_PER_SECOND as u64;

/// How far in front of its bearer's middle a shield is set, past their own
/// radius, in units.
pub const SET_AHEAD: i64 = 40;

/// What can be seen of a shield standing on the ground, and which way it
/// faces: saved in what characters remember (`ground::Load`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlacedShield {
    pub form: ShieldForm,
    pub quality: Option<Quality>,
    /// The size it was made at.
    pub size: Size,
    pub heading: Heading,
}

impl PlacedShield {
    /// This item, if it is a shield standing on the ground.
    pub fn of(item: &Item) -> Option<Self> {
        let Some(ItemForm::Shield(form)) = &item.form else {
            return None;
        };
        Some(Self {
            form: **form,
            quality: item.quality,
            size: item.made.size,
            heading: form.placed?,
        })
    }

    /// Half its width across, in units.
    pub fn half_width(&self) -> i64 {
        let mm = i64::from(self.form.width) * 10 * i64::from(self.size.quarters()) / 4;
        mm / i64::from(crate::combat::MM_PER_UNIT) / 2
    }

    /// Whether, standing at `at`, it is between a shot from `from` and
    /// someone of `size` at `behind`: they are no more than `SHELTER_DEPTH`
    /// behind it, the shot comes from in front of it, and its line crosses
    /// it within its half width and their radius.
    pub fn shelters(&self, at: Spot, (behind, size): (Spot, Size), from: Spot) -> bool {
        let (fx, fy) = self.heading.unit();
        // Along its facing (in front positive) and across it, in units.
        let along = |spot: Spot| ((spot.x - at.x) * fx + (spot.y - at.y) * fy) / UNIT;
        let across = |spot: Spot| ((spot.y - at.y) * fx - (spot.x - at.x) * fy) / UNIT;
        let (back, front) = (along(behind), along(from));
        if !(-SHELTER_DEPTH..0).contains(&back) || front <= 0 {
            return false;
        }
        // Where the line from the shot to them crosses its face.
        let (side_from, side_behind) = (across(from), across(behind));
        let crossing = side_from + (side_behind - side_from) * front / (front - back);
        crossing.abs() <= self.half_width() + size.radius()
    }

    /// The chance, per mille, it stops a shot at someone of this kind and
    /// size crouched behind it: its height against what of theirs shows, at
    /// most `MOST_COVER`.
    pub fn cover_for(&self, kind: CreatureKind, size: Size) -> u32 {
        let tall = Frame::of(kind).map_or(1750, |frame| i64::from(frame.height));
        let shows = (tall * i64::from(size.quarters()) / 4 * CROUCHED / 1000).max(1);
        let high = i64::from(self.form.height) * 10 * i64::from(self.size.quarters()) / 4;
        (high * 1000 / shows).clamp(0, i64::from(MOST_COVER)) as u32
    }

    /// Where a bearer of `size` at `at` facing `heading` sets it: just in
    /// front of them.
    pub fn set_at(at: Spot, size: Size, heading: Heading) -> Spot {
        let (fx, fy) = heading.unit();
        let ahead = size.radius() + SET_AHEAD;
        Spot::new(at.x + fx * ahead / UNIT, at.y + fy * ahead / UNIT)
    }

    /// Its form's bytes, to order by (`Load` is ordered, its forms aren't).
    fn key(&self) -> Vec<u8> {
        postcard::to_allocvec(self).unwrap_or_default()
    }
}

impl PartialOrd for PlacedShield {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PlacedShield {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key().cmp(&other.key())
    }
}

impl Item {
    /// Which way it faces, if it is a shield standing on the ground.
    pub fn placed_heading(&self) -> Option<Heading> {
        match &self.form {
            Some(ItemForm::Shield(shield)) => shield.placed,
            _ => None,
        }
    }

    /// It set on the ground facing `heading` (a shield; anything else as it
    /// is), or taken up again with `None`.
    pub fn placed(mut self, heading: Option<Heading>) -> Self {
        if let Some(ItemForm::Shield(shield)) = &mut self.form {
            shield.placed = heading;
        }
        self
    }
}
