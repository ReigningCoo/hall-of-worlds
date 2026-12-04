use super::*;
use crate::herb::Rgb;

#[test]
fn every_name_is_its_own_nearest() {
    for (name, at) in COLOUR_NAMES {
        assert_eq!(colour_name(at), name);
    }
}

#[test]
fn blending_averages_by_the_millilitre() {
    let red = Tint {
        colour: Rgb(200, 0, 0),
        fixed: true,
    };
    let blue = Tint {
        colour: Rgb(0, 0, 200),
        fixed: true,
    };
    let even = red.blend(100, blue, 100);
    assert_eq!(even.colour, Rgb(100, 0, 100));
    assert!(even.fixed);
    let mostly_red = red.blend(300, blue, 100);
    assert_eq!(mostly_red.colour, Rgb(150, 0, 50));
    // Halves round up.
    let odd = Tint {
        colour: Rgb(1, 0, 0),
        fixed: true,
    };
    assert_eq!(odd.blend(1, blue, 1).colour, Rgb(1, 0, 100));
}

#[test]
fn an_unfixed_dye_makes_the_blend_unfixed() {
    let fixed = Tint {
        colour: Rgb(10, 10, 10),
        fixed: true,
    };
    let loose = Tint {
        fixed: false,
        ..fixed
    };
    assert!(!fixed.blend(500, loose, 1).fixed);
    assert_eq!(loose.name(), "Unfixed Black Dye");
    assert_eq!(fixed.name(), "Black Dye");
}

#[test]
fn nothing_poured_changes_nothing() {
    let tint = Tint {
        colour: Rgb(9, 8, 7),
        fixed: false,
    };
    assert_eq!(tint.blend(0, tint, 0), tint);
}

#[test]
fn garments_blended_colours_save_and_load_by_name() {
    use crate::armour::Dye;
    let blend = Dye::Blend(Rgb(46, 42, 112));
    assert_eq!(blend.name(), "Indigo");
    let saved = ron::to_string(&blend).unwrap();
    assert_eq!(ron::from_str::<Dye>(&saved).unwrap(), blend);
    // Older saves' dyes load as before.
    assert_eq!(ron::from_str::<Dye>("Red").unwrap(), Dye::Red);
}
