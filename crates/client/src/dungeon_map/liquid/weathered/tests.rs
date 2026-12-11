use super::*;

const BASE: f32 = 0.4;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn clear_mild_weather_keeps_the_base() {
    assert!(near(crust_share(BASE, 0.0, 15.0), 0.4));
}

#[test]
fn rain_adds_up_to_a_fifth_by_how_hard_it_falls() {
    assert!(near(crust_share(BASE, 1.0, 15.0), 0.6));
    assert!(near(crust_share(BASE, 0.5, 15.0), 0.5));
    assert!(near(crust_share(BASE, 3.0, 15.0), 0.6));
}

#[test]
fn frost_ramps_in_over_the_last_two_degrees() {
    assert!(near(crust_share(BASE, 0.0, 2.0), 0.4));
    assert!(near(crust_share(BASE, 0.0, 1.0), 0.45));
    assert!(near(crust_share(BASE, 0.0, 0.0), 0.5));
    assert!(near(crust_share(BASE, 0.0, -20.0), 0.5));
}

#[test]
fn snow_and_frost_add_up_to_seventy_percent() {
    assert!(near(crust_share(BASE, 1.0, -5.0), 0.7));
}

#[test]
fn heat_thins_it_from_thirty_degrees_to_a_fifth_at_forty() {
    assert!(near(crust_share(BASE, 0.0, 30.0), 0.4));
    assert!(near(crust_share(BASE, 0.0, 35.0), 0.3));
    assert!(near(crust_share(BASE, 0.0, 40.0), 0.2));
    assert!(near(crust_share(BASE, 0.0, 55.0), 0.2));
    // Rain's crust still comes on top.
    assert!(near(crust_share(BASE, 1.0, 45.0), 0.4));
}

#[test]
fn easing_moves_most_of_the_way_in_a_few_seconds() {
    assert!(near(ease_crust(0.4, 0.6, 0.0), 0.4));
    let soon = ease_crust(0.4, 0.6, 0.5);
    assert!(soon > 0.4 && soon < 0.5);
    assert!((ease_crust(0.4, 0.6, 6.0) - 0.6).abs() < 0.01);
    let back = ease_crust(0.6, 0.4, 1.5);
    assert!(back < 0.6 && back > 0.4);
}
