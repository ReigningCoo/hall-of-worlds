//! `RangedForm`: one ranged weapon as made, its name, cells and weight.

use serde::{Deserialize, Serialize};

use super::table::{Cells, Row, row};
use super::{Construction, Design, Family, Profile, Spanning};
use crate::creature::Size;
use crate::item::{MAX_SHAPE_SIDE, Shape};
use crate::material::Material;

/// What one ranged weapon is like, rolled once. Lengths are whole millimetres
/// and draws whole kgf, at an ordinary person's scale: an item's size goes on
/// top (`grams_at`, `draw_at`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RangedForm {
    pub design: Design,
    /// Its length (`Row::length` says of what).
    pub length: u16,
    /// Its draw in kgf, for bows and crossbows; 0 for the rest.
    pub draw: u16,
    /// Its main part's material (`Row::mains`).
    pub main: Material,
    /// Its second part's, if it has one (`Row::seconds`).
    pub second: Option<Material>,
    /// A bow's profile.
    pub profile: Option<Profile>,
    /// A crossbow's spanning class.
    pub spanning: Option<Spanning>,
    /// Bolas' weights; 0 for the rest.
    pub count: u8,
    /// Made at another size by a roll, so called by its generic name.
    pub generic_only: bool,
}

/// Length of a crossbow's prod for each mm of its stock, per mille.
const PROD_PER_MILLE: u32 = 700;
/// A crossbow's stock across, in mm².
const STOCK_AREA_MM2: u32 = 3000;
/// A crossbow's nut, trigger and fittings, in grams.
const CROSSBOW_FITTINGS: u32 = 100;
/// A bow's string, grip and nocks, in grams.
const BOW_FITTINGS: u32 = 30;

impl RangedForm {
    pub fn family(&self) -> Family {
        self.design.family()
    }

    /// What it is called: its design's name, or its generic one if scaled.
    pub fn name(&self) -> &'static str {
        match self.generic_only {
            true => self.design.generic().name(),
            false => self.design.name(),
        }
    }

    /// How many hands it takes: 1 or 2.
    pub fn hands(&self) -> u8 {
        row(self.design).hands
    }

    /// A bow's or crossbow's construction, from its limbs' or prod's material.
    pub fn construction(&self) -> Option<Construction> {
        self.family().draws().then(|| Construction::of(self.main))
    }

    /// The cells it takes at its ordinary size, an item's size going on top.
    pub fn shape(&self) -> Shape {
        let long = |per_mm: u16| {
            let long = (u32::from(self.length) + u32::from(per_mm) / 2) / u32::from(per_mm);
            long.clamp(1, u32::from(MAX_SHAPE_SIDE)) as u8
        };
        match row(self.design).cells {
            Cells::Long { wide, per_mm } => Shape::rectangle(wide, long(per_mm)),
            Cells::Square { per_mm } => Shape::rectangle(long(per_mm), long(per_mm)),
            Cells::Fixed(shape) => shape,
        }
    }

    /// What it weighs at its ordinary size, in grams: bows and crossbows from
    /// their limbs' or prod's size for their draw, the rest along their row's
    /// weights by length and material.
    pub fn grams(&self) -> u32 {
        let row = row(self.design);
        match self.family() {
            Family::Bow => {
                let limbs = u32::from(self.length) * limb_area(self.main, self.draw);
                limbs * self.main.density() / 10_000 + BOW_FITTINGS
            }
            Family::Crossbow => {
                let stock_wood = self.second.unwrap_or(Material::Wood);
                let stock = u32::from(self.length) * STOCK_AREA_MM2 * stock_wood.density();
                let prod_mm = u32::from(self.length) * PROD_PER_MILLE / 1000;
                let prod = prod_mm * limb_area(self.main, self.draw) * self.main.density();
                (stock + prod) / 10_000 + CROSSBOW_FITTINGS
            }
            _ => along_row(row, self),
        }
    }

    /// What a crossbow's prod weighs at its ordinary size, in grams (a smith's
    /// part, `shared::part`); 0 for anything else.
    pub fn prod_grams(&self) -> u32 {
        if self.family() != Family::Crossbow {
            return 0;
        }
        let prod_mm = u32::from(self.length) * PROD_PER_MILLE / 1000;
        prod_mm * limb_area(self.main, self.draw) * self.main.density() / 10_000
    }

    /// What it weighs at this size: size in each direction, so twice as big
    /// is eight times as heavy.
    pub fn grams_at(&self, size: Size) -> u32 {
        let quarters = u64::from(size.quarters());
        (u64::from(self.grams()) * quarters * quarters * quarters / 64) as u32
    }

    /// Its draw at this size: by the limbs' cross-section, so twice as big
    /// draws four times as heavy.
    pub fn draw_at(&self, size: Size) -> u16 {
        let quarters = u64::from(size.quarters());
        (u64::from(self.draw) * quarters * quarters / 16).min(u64::from(u16::MAX)) as u16
    }
}

/// A bow's limbs' or a crossbow's prod's cross-section in mm², for this draw:
/// thicker the stronger, horn and metal thinner for the same. First guesses,
/// for a yew longbow of 70 kgf near 800 g and a steel bow near 900 g.
fn limb_area(material: Material, draw: u16) -> u32 {
    let draw = u32::from(draw);
    match Construction::of(material) {
        Construction::SelfBow | Construction::Laminated => 150 + draw * 6,
        Construction::Composite => 60 + draw * 3,
        Construction::Metal => 20 + draw * 27 / 20,
    }
}

/// A weight along its row's, by where its length falls, for its main
/// material against the row's first; bolas by their weights, two counted.
fn along_row(row: &Row, form: &RangedForm) -> u32 {
    let (short, long) = row.length;
    let (light, heavy) = row.grams;
    let span = u32::from(long.saturating_sub(short)).max(1);
    let past = u32::from(form.length.clamp(short, long) - short);
    let grams = light + (heavy - light) * past / span;
    let reference = row
        .mains
        .first()
        .map_or(form.main, |&(material, _)| material);
    let grams = grams * form.main.density() / reference.density().max(1);
    match form.count {
        0 => grams,
        count => grams * u32::from(count) / 2,
    }
}
