# shared: weather

Cloud cover and rain at any place and time, from the public terrain seed and the server's clock, so every client draws the same sky; and, from the climate and the ground's height, the cloud base, weather fog and whether anything falls there (fog plan PR 3).

## Files

- `crates/shared/src/weather.rs`: `WeatherField`, `WeatherSample`, private `Simplex4`. Golden, range, wrap and variety tests.
- `crates/shared/src/weather/fog.rs`: `Outdoors`, `WeatherField::cloud_base` and `outdoors`, `precipitates`, `snow_lies`, `cloud_base_of`, `outdoors_of`, `SNOW_BELOW`, `LIES_BELOW`. Tests (`fog/tests.rs`): golden bases, damp and cold lower, hill fog, mist, nothing falls at or above the base, snow lies only cold, ranges.
- `crates/shared/src/weather/lightning.rs`: `WeatherField::lightning`, `LIGHTNING_RAIN`, `LIGHTNING_WARMEST`, `LIGHTNING_AREA`. Tests: none below the threshold or in sleet and snow, how often, shared across an area, golden seconds.

## Public API

- `WeatherField::new(&WorldParams)`, `.sample(x, y, hours) -> WeatherSample` (`hours`: fractional game hours since the world began).
- `WeatherSample { cover, rain }`, both `0..=1`.
- `WeatherField::lightning(x, y, sample, temperature, second) -> bool`: whether lightning flashes there in that whole second of the server's clock. Only where `rain` is above `LIGHTNING_RAIN` (0.85) and the temperature (`climate`'s) is at least `LIGHTNING_WARMEST` (0.3, the shaders' sleet line); up to 9% of seconds in the worst of a storm, none at the threshold. Rolled by position hash on `LIGHTNING_AREA` (32-point) squares (`lightning_area(x, y)`), so players near each other see the same flashes.

- `WeatherField::cloud_base(x, y, hours, climate) -> i32` (metres above sea; lower in damp, cold, cloudy and rainy air, at least 150), `outdoors((x, y), hours, climate, ground_metres, misty_hour) -> Outdoors { weather, cloud_base, fog, precipitates, snow_lies }`: `fog` (`fog::FogDensity`) is hill fog by cover where the ground nears or passes the base plus mist where moist and clear below 1500 m at `misty_hour` (`celestial::Celestial::misty_hour`); `precipitates` is rain falling with the ground below the base (owner: nothing falls in or above the cloud); `snow_lies` while it falls colder than `LIES_BELOW` (0.15; `SNOW_BELOW` 0.2 is the shaders' snow line). `precipitates(...)`, `snow_lies(...)` the same alone; `cloud_base_of` and `outdoors_of` from samples already taken. `climate` at sea level, as drawn rain takes it.

## Depends on

- `shared::rng`, `shared::world`, `shared::climate`, `shared::fog`, `libm`.

## Used by

- Client `common` (`CurrentWorld::weather`), `world_map::sky` (no rain drawn at or above the base), `dungeon_map::rain`; server `ServerWorld::lightning_at` (only where it `precipitates`), `outdoors_at` (`server_world/weather.rs`), `catches_rain`; `potion::catches_rain`'s `falls`.

## Notes

- `Simplex4` is hand-written, since `fastnoise-lite` stops at 3D and the east-west wrap already uses three dimensions (time is the fourth). Only `+ - * /` and `floor`, seeded by shuffling its table.
- Single clouds on top of larger, slower fronts, with the whole sky drifting east (`WIND`, public: the client's grass and trees bend that way).
- Rain or snow isn't decided here: the client combines `rain` with `shared::climate`'s temperature.
- The weather fog is floats, so only the server works it out and sends it (`ServerMessage::Weather`); clients draw rain by `precipitates` the server sent for their level, and on the world map work it out themselves (purely visual).
- Takes the world's clock, a float that only counts up (`ServerClock` on the client).
