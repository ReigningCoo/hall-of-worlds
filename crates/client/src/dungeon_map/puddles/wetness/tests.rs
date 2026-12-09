use super::*;

/// Rain of `how` from hour 10 to hour 12, none otherwise.
fn shower(how: f64) -> impl Fn(f64) -> f64 {
    move |hours| {
        if (10.0..12.0).contains(&hours) {
            how
        } else {
            0.0
        }
    }
}

const WARM: f64 = 0.5;
const COLD: f64 = 0.1;

#[test]
fn dry_without_rain() {
    let ground = wetness(|_| 0.0, 100.0, WARM);
    assert_eq!(ground, Wetness::default());
}

#[test]
fn heavy_rain_fills_puddles() {
    let ground = wetness(shower(1.0), 11.9, WARM);
    assert!(ground.wet > 0.95, "{ground:?}");
    assert_eq!(ground.snow, 0.0);
}

#[test]
fn light_rain_fills_less() {
    let light = wetness(shower(0.2), 11.9, WARM).wet;
    let heavy = wetness(shower(0.6), 11.9, WARM).wet;
    assert!(light > 0.1 && light < heavy, "{light} {heavy}");
}

#[test]
fn puddles_dry_after_rain() {
    let soon = wetness(shower(1.0), 12.5, WARM).wet;
    let later = wetness(shower(1.0), 15.0, WARM).wet;
    let gone = wetness(shower(1.0), 20.0, WARM).wet;
    assert!(soon > later && later > gone, "{soon} {later} {gone}");
    assert!(gone < 0.01, "{gone}");
}

#[test]
fn cold_gives_snow_that_lasts() {
    let falling = wetness(shower(1.0), 11.9, COLD);
    assert_eq!(falling.wet, 0.0);
    assert!(falling.snow > 0.9, "{falling:?}");
    // Puddles would be long gone; snow is still there.
    let after = wetness(shower(1.0), 20.0, COLD).snow;
    assert!(after > 0.3, "{after}");
}
