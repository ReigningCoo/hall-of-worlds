//! The cubes a skin is found in.

use shared::body::Layout;
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::livestock::Stage;

use super::super::{is_animal, solids};
use super::*;

/// Blocks passed over as well off the skin are: every corner on the side it is said to
/// be, so there is no hole or lump where one was wrongly passed over.
#[test]
fn no_corner_is_on_the_wrong_side_of_the_skin() {
    for kind in CreatureKind::ALL {
        for stage in [Stage::Adult, Stage::Juvenile, Stage::Young] {
            let Some(layout) = Layout::of_stage(kind, Gender::Male, stage).filter(is_animal) else {
                continue;
            };
            let blend = solids(&layout);
            let grid = Grid::of(&blend);
            let [wide, tall, long] = grid.size;
            let mut wrong = 0;
            for z in 0..long {
                for y in 0..tall {
                    for x in 0..wide {
                        let truly = blend.outside(grid.corner([x, y, z])) < 0.0;
                        wrong += usize::from(truly != grid.inside([x, y, z]));
                    }
                }
            }
            assert_eq!(wrong, 0, "{kind:?} {stage:?}");
        }
    }
}
