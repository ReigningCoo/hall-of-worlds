//! Fog on a level (fog plan PR 2, `shared::fog`): the level's outdoor fog,
//! lying only on outside cells (`Cell::is_outside`), and spell fog by cell
//! (steam at `fog::STEAM`). A cell's fog is the larger of the two. Sight lines
//! (`line_is_clear`, `spots_are_clear`, `Sight`) add up the fog they cross;
//! light ignores it, and so does what flies (`walls_are_clear`). Lying snow (fog plan PR 3) is kept here too, as weather
//! on outside cells. The server sets them all; the client is told of them.

use super::Level;
use crate::fog::FogDensity;

impl Level {
    /// How thick the fog is on `(x, y)`: the larger of the outdoor fog (on an
    /// outside cell) and the spell fog there.
    pub fn fog_at(&self, x: i64, y: i64) -> FogDensity {
        let outdoor = if self.outdoor_fog > 0 && self.cell(x, y).is_outside() {
            self.outdoor_fog
        } else {
            0
        };
        outdoor.max(self.spell_fog_at(x, y))
    }

    /// The spell fog on `(x, y)`, 0 for none.
    pub fn spell_fog_at(&self, x: i64, y: i64) -> FogDensity {
        self.spell_fog.get(&(x, y)).copied().unwrap_or(0)
    }

    /// Sets the spell fog on `(x, y)`; 0 clears it.
    pub fn set_spell_fog(&mut self, x: i64, y: i64, density: FogDensity) {
        if density == 0 {
            self.spell_fog.remove(&(x, y));
        } else {
            self.spell_fog.insert((x, y), density);
        }
    }

    /// Every cell with spell fog, and how thick.
    pub fn spell_fog(&self) -> impl Iterator<Item = ((i64, i64), FogDensity)> + '_ {
        self.spell_fog
            .iter()
            .map(|(&cell, &density)| (cell, density))
    }

    /// The fog over the level's outside cells, from the weather.
    pub fn outdoor_fog(&self) -> FogDensity {
        self.outdoor_fog
    }

    /// Sets the fog over the level's outside cells.
    pub fn set_outdoor_fog(&mut self, density: FogDensity) {
        self.outdoor_fog = density;
    }

    /// Whether snow lies on the level's outside cells, from the weather.
    pub fn snow_lies(&self) -> bool {
        self.snow_lies
    }

    /// Sets whether snow lies on the level's outside cells.
    pub fn set_snow_lies(&mut self, lies: bool) {
        self.snow_lies = lies;
    }

    /// Whether snow lies on `(x, y)`: an outside cell, with snow lying
    /// (`noise::Footsteps::on_snow` quietens steps there).
    pub fn snow_at(&self, x: i64, y: i64) -> bool {
        self.snow_lies && self.cell(x, y).is_outside()
    }

    /// Whether any fog lies anywhere on the level, so lines can skip it.
    pub(super) fn has_fog(&self) -> bool {
        self.outdoor_fog > 0 || !self.spell_fog.is_empty()
    }
}
