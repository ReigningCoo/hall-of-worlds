//! Archers' sidearms (mob combat abilities plan PR 1).

use shared::creature::CreatureKind;
use shared::item::{Inventory, ItemKind, Quality};
use shared::mob::Habitat;
use shared::sheet::Attributes;

use super::super::gear::{dressed, record_of};
use super::super::tests::player;
use super::super::{ATTACK_GAP, cells_apart};
use super::tests::{bow_and_arrows, goblin_carrying, the_mob, told};
use super::{Archery, stow, with_sidearm};
use crate::connections::tests::TestClient;

/// A goblin's longbow and `arrows` arrows, with the sidearm it is made with.
fn armed(arrows: u32) -> Inventory {
    let mut carrying = bow_and_arrows(arrows);
    with_sidearm(&mut carrying, TestClient::new().world.made_now());
    carrying
}

/// The mob's saved gear.
fn gear(test: &mut TestClient) -> Inventory {
    let mob = the_mob(test);
    let site = mob.kept_with(test.client.visit.as_ref().unwrap().id());
    let keep = (mob.id, mob.home_level, mob.home);
    record_of(&mut test.world, site, keep).gear.clone().unwrap()
}

fn holds(carrying: &Inventory, kind: ItemKind) -> bool {
    (carrying.worn.iter()).any(|item| item.kind == kind && item.is_held())
}

#[test]
fn an_archer_is_made_with_a_sidearm_hung_at_its_belt() {
    let carrying = armed(12);
    let archery = Archery::of(&carrying).expect("a bow");
    let sidearm = archery.sidearm.expect("a sidearm");
    assert!(carrying.is_sheathed(sidearm.weapon), "not hung at the belt");
    // A goblin's longbow is too long for its pack.
    assert!(sidearm.drops);
    assert!(carrying.worn.iter().any(|item| item.kind == ItemKind::Belt));
}

#[test]
fn drawing_from_the_belt_is_quicker_than_from_the_pack() {
    let carrying = armed(12);
    let launcher = carrying.held_launcher().unwrap().item.id;
    let drawn = stow::sidearm_draw(&carrying, launcher).unwrap();
    let (sidearm, hung) = (drawn.weapon, drawn.cost);
    // The same weapon taken out of its holder into the pack first.
    let mut unhung = carrying.clone();
    let to = shared::item::Holder::Inventory;
    let (x, y, turned) = (unhung.first_place_for(sidearm, to, Default::default())).unwrap();
    unhung.move_item(sidearm, to, x, y, turned).unwrap();
    let from_pack = stow::sidearm_draw(&unhung, launcher).unwrap().cost;
    assert!(
        hung < from_pack,
        "{hung} from the belt, {from_pack} from the pack"
    );
}

#[test]
fn orc_and_kobold_archers_are_made_with_a_sidearm() {
    let land = Habitat::typical(shared::climate::Biome::Tundra);
    let made_at = TestClient::new().world.made_now();
    let attributes = Attributes::default();
    for (kind, launcher) in [
        (CreatureKind::Orc, ItemKind::Bow),
        (CreatureKind::Orc, ItemKind::Crossbow),
        (CreatureKind::Kobold, ItemKind::Sling),
        (CreatureKind::Goblin, ItemKind::Sling),
    ] {
        let gear = [(launcher, Some(Quality::Common))];
        let carrying = dressed(kind, &attributes, &gear, 0, made_at, &land);
        let archery = Archery::of(&carrying).expect("a launcher");
        assert!(archery.sidearm.is_some(), "{kind:?} with a {launcher:?}");
    }
}

#[test]
fn out_of_ammunition_an_archer_drops_its_longbow_and_fights_with_its_sidearm() {
    let mut test = goblin_carrying(4, armed(0));
    told(&mut test, 200);
    let mob = the_mob(&test);
    let gear = gear(&mut test);
    assert!(holds(&gear, ItemKind::Knife), "no knife in hand");
    assert_eq!(gear.count_of(ItemKind::Bow), 0, "still has the bow");
    let site = test.client.visit.as_ref().unwrap().id();
    let lying = (test.world.site(site).levels.values())
        .flat_map(|level| level.ground.values().flatten())
        .any(|item| item.kind == ItemKind::Bow);
    assert!(lying, "the bow isn't on the ground");
    assert!(cells_apart(mob.position, player(&test)) <= ATTACK_GAP);
}

/// A goblin's sling, shot for it and its sidearm, as a goblin is made: one
/// whose sling (rolled 1 to 5 cells long) fits its pack.
fn goblin_slinger() -> Inventory {
    let land = Habitat::typical(shared::climate::Biome::Tundra);
    let made_at = TestClient::new().world.made_now();
    let gear = [(ItemKind::Sling, Some(Quality::Common))];
    let attributes = Attributes::default();
    let fits = |carrying: &Inventory| {
        let launcher = carrying.held_launcher().unwrap().item.id;
        stow::sidearm_draw(carrying, launcher).is_some_and(|sidearm| !sidearm.drops)
    };
    (0..50)
        .map(|_| dressed(CreatureKind::Goblin, &attributes, &gear, 0, made_at, &land))
        .find(fits)
        .expect("a sling that fits")
}

#[test]
fn what_fits_the_pack_goes_into_it() {
    let mut carrying = goblin_slinger();
    let launcher = carrying.held_launcher().unwrap().item.id;
    let sidearm = stow::sidearm_draw(&carrying, launcher).expect("a sidearm");
    stow::draw(&mut carrying, launcher, sidearm.weapon).expect("drawn");
    assert!(carrying.find(launcher).is_some());
    assert!(Archery::of(&carrying).is_some_and(|archery| !archery.in_hand));
}

#[test]
fn with_ammunition_and_room_it_swaps_back() {
    let mut carrying = goblin_slinger();
    let launcher = carrying.held_launcher().unwrap().item.id;
    let sidearm = stow::sidearm_draw(&carrying, launcher).unwrap().weapon;
    let sheathed = carrying.is_sheathed(sidearm);
    stow::draw(&mut carrying, launcher, sidearm).expect("drawn");
    let mut test = goblin_carrying(8, carrying);
    assert!(!the_mob(&test).archery.unwrap().in_hand);
    told(&mut test, 100);
    assert!(
        the_mob(&test).archery.unwrap().in_hand,
        "never swapped back"
    );
    let gear = gear(&mut test);
    assert!(holds(&gear, ItemKind::Sling));
    assert_eq!(
        gear.is_sheathed(sidearm),
        sheathed,
        "not put back as it was"
    );
}
