use shared::furniture::{FURNITURE_KINDS, FurnitureForm, designs, sizes};
use shared::material::Material;

use super::{build, cells};
use crate::item_art::ranged::fit::{Fit, fitted, inside};
use crate::item_art::ranged::model::Stuff;

/// Every design and size of every furniture item is drawn, in its own wood,
/// inside its picture with room for its edge.
#[test]
fn every_furniture_item_stays_inside_its_picture() {
    for kind in FURNITURE_KINDS {
        for furniture in designs(kind) {
            for size in sizes(furniture) {
                let form = FurnitureForm {
                    furniture,
                    size,
                    wood: Material::Oak,
                };
                let placed = fitted(&build(&form), cells(&form), Fit::Even);
                let wood = placed.iter().any(|(stuff, _)| *stuff == Stuff::Main);
                assert!(wood, "{form:?} has no wood");
                assert!(inside(&placed, cells(&form)), "{form:?} past its picture");
            }
        }
    }
}
