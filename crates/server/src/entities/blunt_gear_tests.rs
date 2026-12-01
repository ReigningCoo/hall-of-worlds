//! Mobs' blunt weapons (blunt weapons plan PR 6): made within what they can
//! carry and lift, as blades are.

use shared::creature::CreatureKind;
use shared::item::{ItemKind, MadeAt, Quality};
use shared::item_form::ItemForm;
use shared::sheet::Sheet;
use shared::world::WorldSeed;

use super::gear::dressed;

#[test]
fn mobs_only_get_blunt_weapons_they_can_carry_and_lift() {
    let made_at = MadeAt {
        world: WorldSeed::new(1).id(),
        minute: 0,
    };
    let land = shared::mob::Habitat::typical(shared::climate::Biome::Grassland);
    for kind in [CreatureKind::Goblin, CreatureKind::Orc, CreatureKind::Giant] {
        let lifting = Sheet::new(kind).capacity(kind.def().size) / 2;
        for weapon in [ItemKind::Club, ItemKind::Mace, ItemKind::Flail] {
            let (mut armed, tries) = (0, 50);
            for _ in 0..tries {
                let gear = [(weapon, Some(Quality::Common))];
                let attributes = &Sheet::new(kind).attributes;
                let carrying = dressed(kind, attributes, &gear, 0, made_at, &land);
                assert!(carrying.total_weight() <= lifting);
                let carried = carrying.items.iter().map(|placed| &placed.item);
                let all = carried.chain(carrying.worn.iter());
                let blunt = all
                    .filter(|item| matches!(item.form, Some(ItemForm::Blunt(_))))
                    .count();
                armed += blunt as u32;
            }
            assert_eq!(
                armed, tries,
                "{kind:?} {weapon:?} should always find something"
            );
        }
    }
}
