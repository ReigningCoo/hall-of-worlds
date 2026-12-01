//! Hill shading on the maps (owner's decision): slopes facing the light are
//! lighter and those facing away darker, as if lit by a low sun. The light
//! always comes from the same side of the screen, however the map is turned,
//! and never follows the time of day or the planet's suns. The world map's
//! maps and the grid maps (wilderness and site levels) share it, each with its
//! own exaggeration, as their heights are on different scales.

/// How the ground slopes at a place: height gained going east, and going
/// south, each per the same distance. Flat ground is `[0.0, 0.0]`.
pub(super) type Slope = [f32; 2];

/// How much steeper the world map's slopes look than they are: heights rise a
/// few units over many world points, so without this the shading would hardly
/// show. (The grid maps' is `grid::GRID_RELIEF_EXAGGERATION`.)
pub const RELIEF_EXAGGERATION: f32 = 6.0;
/// The most a slope facing the light is lightened: 0.25 is 25% brighter.
pub const HIGHLIGHT: f32 = 0.22;
/// The most a slope facing away is darkened: 0.25 is 25% darker.
pub const SHADOW: f32 = 0.25;
/// Where the light comes from on the screen, in pixels: right, then down.
/// `(-1.0, -1.0)` is the top-left.
pub const LIGHT_FROM: (f32, f32) = (-1.0, -1.0);

/// The light's direction on the ground for one drawing of a map: which way
/// it comes from in grid units, a unit length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    towards: (f32, f32),
}

impl Light {
    /// From how far the grid moves for a pixel right (`across`) and a pixel
    /// down (`along`) in the picture, so it stays at `LIGHT_FROM` on screen
    /// whichever way the map is turned.
    pub fn for_view(across: (f64, f64), along: (f64, f64)) -> Self {
        let (right, down) = (f64::from(LIGHT_FROM.0), f64::from(LIGHT_FROM.1));
        let x = right * across.0 + down * along.0;
        let y = right * across.1 + down * along.1;
        let length = x.hypot(y);
        let towards = if length > 0.0 {
            ((x / length) as f32, (y / length) as f32)
        } else {
            (0.0, 0.0)
        };
        Self { towards }
    }

    /// A world map colour shaded by its ground's slope. Flat ground keeps its
    /// colour exactly.
    pub fn shade(self, colour: [u8; 3], slope: Slope) -> [u8; 3] {
        self.shade_by(colour, slope, RELIEF_EXAGGERATION)
    }

    /// A colour shaded by its ground's slope made `exaggeration` times
    /// steeper. Flat ground keeps its colour exactly.
    pub fn shade_by(self, colour: [u8; 3], [east, south]: Slope, exaggeration: f32) -> [u8; 3] {
        // Ground rising away from the light faces it: the slope points
        // uphill, the light's direction towards where it comes from.
        let facing = -(east * self.towards.0 + south * self.towards.1) * exaggeration;
        if facing == 0.0 {
            return colour;
        }
        // Eased so the steepest slopes reach the limits without a hard edge.
        let eased = facing / (1.0 + facing.abs());
        let factor = if eased > 0.0 {
            1.0 + eased * HIGHLIGHT
        } else {
            1.0 + eased * SHADOW
        };
        // `as u8` stops at 255, and adding a half rounds without a call into
        // the maths library, as this runs for every sample painted.
        colour.map(|channel| (f32::from(channel) * factor + 0.5) as u8)
    }
}

#[cfg(test)]
mod tests;
