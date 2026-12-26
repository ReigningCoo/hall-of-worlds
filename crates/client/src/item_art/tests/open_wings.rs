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
    let form = |kind, form| (kind, Appearance::default().in_form(kind, form));
    for (kind, looks) in [
        form(CreatureKind::Dragon, DragonForm::Winged),
        form(CreatureKind::Dragon, DragonForm::FourWinged),
        (CreatureKind::Wyvern, Appearance::default()),
    ] {
        for stage in [Stage::Young, Stage::Adult] {
            let look = character_look_at(kind, Gender::Neutral, stage, &looks, &[]);
            let inwards = built(&look.unwrap()).wings_inside_out(Moment::Flying(0.25));
            println!("{kind:?} {looks:?} {stage:?}: {inwards:.3}");
            assert!(inwards < 0.1, "{kind:?} {looks:?} {stage:?}: {inwards}");
        }
    }
}
