//! The bestiary's peoples' gear (bestiary plan PR 2): minotaurs' weapons
//! two-handed, birdfolk's one-handed, a scorpion man's shield held beside
//! his spear.

use shared::combat::Wielded;
use shared::creature::CreatureKind;
use shared::item::{ItemKind, MadeAt, Quality};
use shared::sheet::Sheet;
use shared::wear::takes_one_place;
use shared::world::WorldSeed;

use super::gear::dressed;

fn made_at() -> MadeAt {
    MadeAt {
        world: WorldSeed::new(1).id(),
        minute: 0,
    }
}

#[test]
fn minotaurs_swing_two_handed_weapons_and_birdfolk_one_handed_ones() {
    let land = shared::mob::Habitat::typical(shared::climate::Biome::Grassland);
    let wanted = [
        (CreatureKind::Minotaur, ItemKind::Axe, false),
        (CreatureKind::Minotaur, ItemKind::Hammer, false),
        (CreatureKind::Birdfolk, ItemKind::Sling, true),
        (CreatureKind::Birdfolk, ItemKind::ThrowingDart, true),
    ];
    for (kind, item, one_handed) in wanted {
        let attributes = &Sheet::new(kind).attributes;
        let mut made = 0;
        for _ in 0..20 {
            let gear = [(item, Some(Quality::Common))];
            let carrying = dressed(kind, attributes, &gear, 0, made_at(), &land);
            for weapon in carrying.spilled().iter().filter(|one| one.kind == item) {
                assert_eq!(takes_one_place(weapon), one_handed, "{kind:?} {item:?}");
                made += 1;
            }
        }
        assert!(made >= 15, "{kind:?} {item:?}: {made}");
    }
}

#[test]
fn scorpion_men_hold_a_shield_beside_a_spear() {
    let land = shared::mob::Habitat::typical(shared::climate::Biome::Desert);
    let kind = CreatureKind::ScorpionMan;
    let gear = [
        (ItemKind::Spear, Some(Quality::Common)),
        (ItemKind::Shield, Some(Quality::Common)),
    ];
    let attributes = &Sheet::new(kind).attributes;
    // Every time: a spear beside a shield is always a one-handed one (it was
    // two-handed about one time in three, leaving the shield in the pack).
    for n in 0..50 {
        let carrying = dressed(kind, attributes, &gear, 0, made_at(), &land);
        let wielded = Wielded::of(&carrying);
        assert!(wielded.shield.is_some(), "dressing {n}");
    }
}
