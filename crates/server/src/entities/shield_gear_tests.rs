//! Mobs' shields (shields plan PR 9): their kind's, held in the other hand.

use shared::combat::Wielded;
use shared::creature::CreatureKind;
use shared::item::{ItemKind, MadeAt, Quality};
use shared::item_form::ItemForm;
use shared::sheet::Sheet;
use shared::shield::Family;
use shared::world::WorldSeed;

use super::gear::dressed;

#[test]
fn goblins_and_orcs_hold_their_shields_beside_a_blade() {
    let made_at = MadeAt {
        world: WorldSeed::new(1).id(),
        minute: 0,
    };
    let land = shared::mob::Habitat::typical(shared::climate::Biome::Grassland);
    for kind in [CreatureKind::Goblin, CreatureKind::Orc] {
        let gear = [
            (ItemKind::ShortSword, Some(Quality::Common)),
            (ItemKind::Shield, Some(Quality::Common)),
        ];
        let attributes = &Sheet::new(kind).attributes;
        let carrying = dressed(kind, attributes, &gear, 0, made_at, &land);
        let held = (carrying.worn.iter())
            .find_map(|item| match &item.form {
                Some(ItemForm::Shield(form)) => Some(form.family()),
                _ => None,
            })
            .expect("a shield held");
        assert_eq!(held, Family::Round);
        let wielded = Wielded::of(&carrying);
        assert!(wielded.shield.is_some(), "{kind:?}");
    }
}
