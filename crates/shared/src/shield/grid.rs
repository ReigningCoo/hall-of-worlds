//! The size grids: what heights and widths each outline is made at, by
//! family, in steps of 5 cm (the research's proposed grids). Every design's
//! row keeps inside its grid (a test checks), so nothing is rolled and thrown
//! away.

use super::{Family, Outline};

/// One size step, in cm.
pub const STEP_CM: u16 = 5;

/// How wide a face may be for its height.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Width {
    /// As wide as high: a round shield's diameter.
    Same,
    /// This share of its height, the least and most, per mille.
    Share(u16, u16),
    /// These widths in cm, whatever its height.
    Cm(u16, u16),
}

impl Width {
    /// The widths allowed at this height, in steps of 5 cm, narrowest first:
    /// never empty, as the step nearest the middle share is kept when no
    /// whole step falls between.
    pub fn at(self, height: u16) -> Vec<u16> {
        let (least, most) = match self {
            Self::Same => return vec![height],
            Self::Share(narrow, wide) => {
                let step = 1000 * u32::from(STEP_CM);
                let narrow = u32::from(height) * u32::from(narrow);
                let wide = u32::from(height) * u32::from(wide);
                let (least, most) = (narrow.div_ceil(step), wide / step);
                if least > most {
                    let nearest = ((narrow + wide) / 2 + step / 2) / step;
                    return vec![nearest.max(1) as u16 * STEP_CM];
                }
                (least as u16 * STEP_CM, most as u16 * STEP_CM)
            }
            Self::Cm(least, most) => (least, most),
        };
        (least..=most).step_by(usize::from(STEP_CM)).collect()
    }
}

/// What an outline is made at in a family.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub outline: Outline,
    pub family: Family,
    /// Heights in cm, the least and most.
    pub height: (u16, u16),
    pub width: Width,
}

impl Grid {
    /// Whether a face this size keeps to the grid.
    pub fn fits(&self, height: u16, width: u16) -> bool {
        let (least, most) = self.height;
        (least..=most).contains(&height)
            && height.is_multiple_of(STEP_CM)
            && self.width.at(height).contains(&width)
    }
}

const fn grid(outline: Outline, family: Family, height: (u16, u16), width: Width) -> Grid {
    Grid {
        outline,
        family,
        height,
        width,
    }
}

/// Every grid. All-metal shields go only to 65 cm (`Construction::most_cm`).
pub const GRIDS: &[Grid] = {
    use Family::{Buckler, Kite, Round, Tower};
    use Outline as O;
    use Width::{Cm, Same, Share};
    &[
        grid(O::Round, Buckler, (20, 45), Same),
        grid(O::Square, Buckler, (30, 40), Cm(30, 40)),
        grid(O::Horns, Buckler, (60, 90), Cm(10, 20)),
        grid(O::Round, Round, (45, 100), Same),
        grid(O::Oval, Round, (70, 110), Share(600, 750)),
        grid(O::Notched, Round, (70, 110), Share(600, 800)),
        grid(O::FigureOfEight, Round, (70, 110), Share(600, 750)),
        grid(O::Crescent, Round, (50, 70), Share(800, 1000)),
        grid(O::Adarga, Round, (50, 90), Share(850, 1000)),
        grid(O::Kite, Kite, (90, 130), Share(450, 550)),
        grid(O::FlatToppedKite, Kite, (85, 120), Share(500, 600)),
        grid(O::Heater, Kite, (60, 90), Share(700, 800)),
        grid(O::Bouche, Kite, (50, 60), Share(750, 850)),
        grid(O::Hungarian, Kite, (70, 100), Share(500, 600)),
        grid(O::CurvedRectangle, Tower, (95, 120), Cm(60, 85)),
        grid(O::LongOval, Tower, (100, 150), Share(420, 600)),
        grid(O::Rectangle, Tower, (55, 130), Cm(40, 55)),
        grid(O::Hexagonal, Tower, (90, 150), Cm(15, 50)),
        grid(O::Leaf, Tower, (90, 150), Cm(15, 50)),
        grid(O::Hourglass, Tower, (90, 150), Cm(15, 50)),
        grid(O::VShaped, Tower, (90, 150), Cm(15, 50)),
        grid(O::Pronged, Tower, (90, 150), Cm(15, 50)),
    ]
};

/// The grid for an outline in a family, if it is made so.
pub fn grid_of(outline: Outline, family: Family) -> Option<&'static Grid> {
    GRIDS
        .iter()
        .find(|grid| grid.outline == outline && grid.family == family)
}
