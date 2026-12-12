use super::*;
use crate::item_art::bottle::liquid::Base;
use crate::item_art::bottle::look::{Glass, Shape, Stopper};
use shared::herb::Stat;
use shared::potion::{Contents, Dose, Water};

fn fizzy() -> LiquidLook {
    let contents = Contents::new([Dose {
        stat: Stat::Agility,
        step: 3,
    }]);
    LiquidLook::of(&contents).expect("a potion")
}

#[test]
fn every_shape_and_stopper_has_its_liquid_inside_its_picture() {
    for shape in Shape::ALL {
        for stopper in Stopper::ALL {
            let bottle = BottleLook {
                shape,
                glass: Glass::Clear,
                stopper,
            };
            let motion = motion_of(&bottle, &fizzy()).expect("fizz moves");
            assert_eq!(motion.mask.len(), MASK_PIXELS * MASK_PIXELS);
            let covered = motion.mask.iter().filter(|&&m| m > 128).count();
            // At least a twentieth of the picture, never all of it.
            let all = MASK_PIXELS * MASK_PIXELS;
            assert!(
                covered > all / 20 && covered < all * 3 / 4,
                "{shape:?} {stopper:?}: {covered}"
            );
            let area = motion.area;
            assert!(
                area.min.cmpgt(Vec2::ZERO).all(),
                "{shape:?} {stopper:?}: {area:?}"
            );
            assert!(
                area.max.cmplt(Vec2::ONE).all(),
                "{shape:?} {stopper:?}: {area:?}"
            );
            // Below the stopper: its top is past the picture's first fifth,
            // and its bottom in the lower half.
            assert!(
                area.min.y > 0.2 && area.max.y > 0.5,
                "{shape:?} {stopper:?}: {area:?}"
            );
            // Nothing is covered outside the area.
            for (i, &m) in motion.mask.iter().enumerate() {
                let at = Vec2::new(
                    (i % MASK_PIXELS) as f32 + 0.5,
                    (i / MASK_PIXELS) as f32 + 0.5,
                ) / MASK_PIXELS as f32;
                assert!(m == 0 || area.contains(at), "{shape:?} {stopper:?}");
            }
        }
    }
}

#[test]
fn still_liquids_get_nothing_moving() {
    let bottle = BottleLook {
        shape: Shape::ALL[0],
        glass: Glass::Clear,
        stopper: Stopper::Cork,
    };
    let toughness = Contents::new([Dose {
        stat: Stat::Toughness,
        step: 3,
    }]);
    let layered = LiquidLook::of(&toughness).unwrap();
    assert!(motion_of(&bottle, &layered).is_none());
    let mut moon = layered;
    moon.main = Base::Water(Water::Moon);
    moon.layered = false;
    moon.sparkles = true;
    assert!(motion_of(&bottle, &moon).is_some_and(|m| m.sparkles));
}

#[test]
fn equal_liquids_move_alike() {
    let bottle = |shape| BottleLook {
        shape,
        glass: Glass::Amber,
        stopper: Stopper::Glass,
    };
    let first = motion_of(&bottle(Shape::ALL[0]), &fizzy()).unwrap();
    let other = motion_of(&bottle(Shape::ALL[3]), &fizzy()).unwrap();
    assert_eq!(first.seed, other.seed);
    assert_eq!(first.main, other.main);
}
