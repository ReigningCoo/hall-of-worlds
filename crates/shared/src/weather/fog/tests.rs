use super::*;
use crate::climate::Climate;
use crate::rng::Seed;
use crate::world::WorldParams;

fn damp(temperature: f64) -> ClimateSample {
    ClimateSample {
        temperature,
        moisture: 0.7,
    }
}

fn sky(cover: f64, rain: f64) -> WeatherSample {
    WeatherSample { cover, rain }
}

// Golden values: the server and its tests agree on these.
#[test]
fn golden_cloud_bases() {
    let bases = [
        cloud_base_of(sky(0.0, 0.0), damp(0.6)),
        cloud_base_of(sky(1.0, 0.9), damp(0.6)),
        cloud_base_of(
            sky(0.0, 0.0),
            ClimateSample {
                temperature: 0.9,
                moisture: 0.1,
            },
        ),
    ];
    assert_eq!(bases, [834, 312, 2688]);
}

#[test]
fn the_cloud_base_is_lower_in_damp_cold_cloudy_rain() {
    let base = |weather, climate| cloud_base_of(weather, climate);
    let dry = ClimateSample {
        temperature: 0.6,
        moisture: 0.2,
    };
    assert!(base(sky(0.5, 0.0), damp(0.6)) < base(sky(0.5, 0.0), dry));
    assert!(base(sky(0.5, 0.0), damp(0.2)) < base(sky(0.5, 0.0), damp(0.8)));
    assert!(base(sky(1.0, 0.0), damp(0.6)) < base(sky(0.2, 0.0), damp(0.6)));
    assert!(base(sky(1.0, 0.8), damp(0.6)) < base(sky(1.0, 0.0), damp(0.6)));
    assert!(
        base(
            sky(1.0, 1.0),
            ClimateSample {
                temperature: 0.0,
                moisture: 1.0
            }
        ) >= 150
    );
}

#[test]
fn high_ground_sits_in_the_cloud() {
    let (weather, climate) = (sky(0.9, 0.0), damp(0.5));
    let base = cloud_base_of(weather, climate);
    let fog = |metres| outdoors_of(weather, climate, metres, 0.0).fog;
    assert_eq!(fog(base - 500), 0);
    assert!(fog(base) > 0);
    assert!(fog(base + 1000) > fog(base));
    assert!(u32::from(fog(base + 1000)) < crate::fog::OPAQUE);
    // No cloud, no hill fog, however high.
    assert_eq!(outdoors_of(sky(0.0, 0.0), climate, 9000, 0.0).fog, 0);
}

#[test]
fn mist_gathers_at_dawn_in_moist_clear_air_low_down() {
    let mist = |climate, metres, hour| outdoors_of(sky(0.0, 0.0), climate, metres, hour).fog;
    assert!(mist(damp(0.5), 100, 1.0) > 20);
    assert_eq!(mist(damp(0.5), 100, 0.0), 0);
    assert_eq!(
        mist(
            ClimateSample {
                temperature: 0.5,
                moisture: 0.2
            },
            100,
            1.0
        ),
        0
    );
    assert_eq!(mist(damp(0.5), 2000, 1.0), 0);
    assert_eq!(outdoors_of(sky(0.6, 0.0), damp(0.5), 100, 1.0).fog, 0);
}

/// Owner: no rain, sleet, snow or hail at or above the cloud base.
#[test]
fn nothing_falls_at_or_above_the_cloud_base() {
    let (weather, climate) = (sky(1.0, 0.7), damp(0.1));
    let base = cloud_base_of(weather, climate);
    let at = |metres| outdoors_of(weather, climate, metres, 0.0);
    assert!(at(base - 1).precipitates && at(base - 1).snow_lies);
    assert!(!at(base).precipitates && !at(base).snow_lies);
    assert!(!at(base + 500).precipitates);
    assert!(!outdoors_of(sky(1.0, 0.0), climate, 0, 0.0).precipitates);
}

#[test]
fn snow_lies_only_when_cold_enough() {
    let at = |temperature| outdoors_of(sky(1.0, 0.7), damp(temperature), 0, 0.0).snow_lies;
    assert!(at(0.1));
    assert!(!at(0.18), "snowing, but not cold enough to lie");
    assert!(!at(0.5));
}

/// Over a stretch of a world and time there is clear air, fog and
/// precipitation cut off by the cloud base on high ground.
#[test]
fn there_is_a_range_of_fog() {
    let world = WorldParams::from_seed(Seed::new(12345));
    let (field, climate) = (WeatherField::new(&world), Climate::new(&world));
    let (mut clear, mut foggy, mut cut_off) = (0, 0, 0);
    for i in 0..4000i64 {
        let (x, y) = (i * 37, i * 53 % 9000 - 4500);
        let hours = i as f64 * 1.7;
        let metres = (i * 7 % 3000) as i32;
        let here = climate.sample(x, y, world.sea_level);
        let outdoors = field.outdoors((x, y), hours, here, metres, 0.5);
        clear += usize::from(outdoors.fog == 0);
        foggy += usize::from(outdoors.fog > 30);
        cut_off += usize::from(outdoors.weather.rain > 0.0 && !outdoors.precipitates);
        assert!(outdoors.cloud_base >= 150 && outdoors.cloud_base < 4000);
    }
    assert!(
        clear > 1000 && foggy > 100 && cut_off > 20,
        "{clear} {foggy} {cut_off}"
    );
}
