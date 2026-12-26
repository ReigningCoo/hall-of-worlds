use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::livestock::Stage;
use shared::sheet::{Appearance, DragonForm};

use super::sheets::model::built;
use crate::animation::Moment;
use crate::item_art::character_look_at;

/// Grown the wrong way, the outline comes through the skin as black patches.
#[test]
fn an_open_wings_outline_grows_out_of_it() {
    for form in [DragonForm::Winged, DragonForm::FourWinged] {
        let looks = Appearance::default().in_form(CreatureKind::Dragon, form);
        for stage in [Stage::Young, Stage::Adult] {
            let look = character_look_at(CreatureKind::Dragon, Gender::Neutral, stage, &looks, &[]);
            let inwards = built(&look.unwrap()).wings_inside_out(Moment::Flying(0.25));
            println!("{form:?} {stage:?}: {inwards:.3}");
            assert!(inwards < 0.1, "{form:?} {stage:?}: {inwards}");
        }
    }
}
