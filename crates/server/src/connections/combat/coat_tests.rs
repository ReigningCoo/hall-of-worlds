//! Poison coatings on the server (ranged weapons plan PR 8): a paste coats a
//! carried sword, a coated blow and a coated arrow wipe off a hit each, and
//! the poison gets into a mob they cut or stab.

use shared::ability::Ability;
use shared::alchemy::{Form, new_mixture};
use shared::coating::{AMMO_HITS, WEAPON_HITS};
use shared::combat::DamageType;
use shared::creature::CreatureKind;
use shared::herb::Stat;
use shared::id::Id;
use shared::item::{Item, ItemKind, Quality, StackLimits};
use shared::item_form::give_form;
use shared::potion::{Contents, Dose};
use shared::protocol::{ClientMessage, Landed, ServerMessage};
use shared::ranged::Design;

use super::tests::{beside, received, run};
use crate::connections::tests::TestClient;
use crate::entities::is_wounded;
use crate::ids::new_id;

const PASTE: u128 = 900;
const SWORD: u128 = 901;

fn give(test: &mut TestClient, item: Item) {
    let given = test
        .client
        .inventory
        .give(item, StackLimits::NONE, &mut new_id);
    assert!(given.is_ok());
}

/// Two pastes of Strength −3 and Health −4.
fn give_paste(test: &mut TestClient) {
    let doses = [
        Dose {
            stat: Stat::Strength,
            step: -3,
        },
        Dose {
            stat: Stat::Health,
            step: -4,
        },
    ];
    let contents = Contents::new(doses);
    let paste = new_mixture(
        Form::Paste,
        contents,
        Quality::Common,
        2,
        Id::for_test(PASTE),
    );
    give(test, paste);
}

fn coat(test: &mut TestClient, target: Id) {
    test.send(&[ClientMessage::Coat {
        paste: Id::for_test(PASTE),
        target,
    }]);
}

fn hits_on(test: &TestClient, id: Id) -> Option<u8> {
    let item = test.client.inventory.find(id)?;
    item.coating().map(|coating| coating.hits)
}

/// Whether a blow or shot that landed on `mob` cut or stabbed it.
fn cut_or_stabbed(said: &[ServerMessage], mob: Id) -> bool {
    said.iter().any(|m| match m {
        ServerMessage::AbilityLanded {
            target: Some(t),
            landed: Landed::Hit { struck, harm, .. },
            ..
        } if *t == mob => harm.milli() > 0 && struck.is_none_or(|s| s.damage != DamageType::Blunt),
        _ => false,
    })
}

#[test]
fn a_coated_sword_poisons_the_mob_it_cuts() {
    let (mut test, mob) = beside(CreatureKind::Dwarf);
    // A fixed id, so the same sword is rolled every run.
    let mut sword = Item::new(Id::for_test(SWORD), ItemKind::Sword);
    give_form(&mut sword, None, &mut new_id);
    let sword_id = sword.id;
    give(&mut test, sword);
    give_paste(&mut test);
    coat(&mut test, sword_id);
    assert_eq!(hits_on(&test, sword_id), Some(WEAPON_HITS));
    let paste = test.client.inventory.find(Id::for_test(PASTE));
    assert_eq!(paste.map(Item::count), Some(1), "one paste used");
    test.client.inventory.wear(sword_id).expect("held");
    test.send(&[ClientMessage::UseAbility {
        ability: Ability::Attack,
        target: Some(mob),
    }]);
    run(&mut test, 20, false);
    let said = received(&mut test);
    assert_eq!(hits_on(&test, sword_id), Some(WEAPON_HITS - 1));
    let alive = super::tests::mob_health(&test, mob).is_some();
    assert_eq!(
        is_wounded(&test.world, mob),
        alive && cut_or_stabbed(&said, mob)
    );
    assert!(
        is_wounded(&test.world, mob),
        "this blow's luck cuts and leaves it alive"
    );
}

#[test]
fn a_paste_without_poison_coats_nothing() {
    let (mut test, _) = beside(CreatureKind::Dwarf);
    let mut sword = Item::new(new_id(), ItemKind::Sword);
    give_form(&mut sword, None, &mut new_id);
    let sword_id = sword.id;
    give(&mut test, sword);
    let kind = Contents::new([Dose {
        stat: Stat::Strength,
        step: 3,
    }]);
    let paste = new_mixture(Form::Paste, kind, Quality::Common, 1, Id::for_test(PASTE));
    give(&mut test, paste);
    coat(&mut test, sword_id);
    assert_eq!(hits_on(&test, sword_id), None);
    assert!(test.client.inventory.find(Id::for_test(PASTE)).is_some());
}

#[test]
fn a_coated_arrow_poisons_and_lands_wiped() {
    let (mut test, mob) = super::shoot::tests::archer(Design::Longbow, 3);
    let mob = mob.expect("a dwarf");
    let arrows = (test.client.inventory.items.iter())
        .find(|placed| placed.item.kind == ItemKind::Arrow)
        .map(|placed| placed.item.id)
        .expect("arrows");
    give_paste(&mut test);
    coat(&mut test, arrows);
    assert_eq!(hits_on(&test, arrows), Some(AMMO_HITS));
    test.send(&[super::shoot::tests::shoot(Some(mob))]);
    let said = super::shoot::tests::run(&mut test, 120);
    assert_eq!(
        hits_on(&test, arrows),
        Some(AMMO_HITS),
        "the rest stay coated"
    );
    let alive = super::tests::mob_health(&test, mob).is_some();
    let poisoned = alive && cut_or_stabbed(&said, mob);
    assert_eq!(is_wounded(&test.world, mob), poisoned);
    assert!(poisoned, "this shot's luck stabs and leaves it alive");
    let lying = super::shoot::tests::on_ground(&mut test);
    assert!(lying.iter().all(|item| item.coating().is_none()));
}
