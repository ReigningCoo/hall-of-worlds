//! The weather on the ground at a world map point (fog plan PR 3): worked out
//! here, by the server alone, as it is all floats, and told to clients.

use shared::world::MINUTES_PER_HOUR;

use super::ServerWorld;

impl ServerWorld {
    /// The weather on the ground at a world map point now
    /// (`WeatherField::outdoors`): the cloud base, the fog, whether anything
    /// falls and whether snow lies. Its climate at sea level, as clients draw
    /// precipitation by.
    pub(crate) fn outdoors_at(&self, (x, y): (i64, i64)) -> shared::weather::Outdoors {
        let hours = self.minutes() / MINUTES_PER_HOUR;
        let climate = self.climate.sample(x, y, self.params.sea_level);
        let ground = self.ground.metres(x, y);
        let misty = self.celestial.misty_hour(hours);
        self.weather.outdoors((x, y), hours, climate, ground, misty)
    }
}
