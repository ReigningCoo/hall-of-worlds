use super::super::sight_lines::{MaskSide, Takes};
use super::*;
use crate::common::RadianceLit;

fn material() -> SurfaceMaterial {
    SurfaceMaterial {
        base: StandardMaterial::default(),
        extension: SightMask::new(Handle::default(), MaskSide::InSight),
    }
}

/// Blood stayed bright red at night: nothing gave it the ground's light.
#[test]
fn takes_the_grounds_radiance_and_no_tint() {
    let mut ground = material().extension;
    let lit = RadianceLit {
        light: Handle::default(),
        rays: Handle::default(),
        tile: UVec2::splat(2),
        gain: 1.0,
        least: 0.0,
        packed: false,
    };
    ground.set_light(Some(&lit), Takes::All);
    let mut blood = material();
    light_as(&mut blood, &ground, Color::BLACK);
    assert!(blood.extension.radiance_lit());
    assert_eq!(blood.base.base_color, Color::WHITE);
}

#[test]
fn takes_the_plants_tint_without_radiance() {
    let night = Color::linear_rgb(0.1, 0.1, 0.15);
    let mut blood = material();
    light_as(&mut blood, &material().extension, night);
    assert!(!blood.extension.radiance_lit());
    assert_eq!(blood.base.base_color, night);
}
