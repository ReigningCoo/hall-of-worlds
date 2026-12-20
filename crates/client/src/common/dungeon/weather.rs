//! The weather outdoors on the level the player is on (fog plan PR 3): the
//! server works it out and tells it (`ServerMessage::Weather`).

use shared::protocol::LevelWeather;

use super::CurrentDungeon;

impl CurrentDungeon {
    /// The server's word on the weather here: its outdoor fog and lying snow
    /// go onto the level, as on the server's copy, and whether rain falls is
    /// kept for drawing it and for Collect Water.
    pub fn set_weather(&mut self, weather: LevelWeather) {
        self.weather = weather;
        self.level.set_outdoor_fog(weather.fog);
        self.level.set_snow_lies(weather.snow_lies);
    }
}
