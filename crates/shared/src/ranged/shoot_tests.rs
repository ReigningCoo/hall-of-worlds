//! Shooting (ranged weapons plan PR 4): timing, energy and harm, accuracy,
//! flight, breaking, Ranged Attack and where shots land.

use super::*;
use crate::ability::{Ability, Learned};
use crate::combat::{Body, Fighter, Guard, Weapon, Wielded};
use crate::creature::{CreatureKind, Size};
use crate::dungeon::Level;
use crate::facing::Heading;
use crate::hit_location::PartKind;
use crate::id::Id;
use crate::item::{Inventory, Item, StackLimits};
use crate::item_form::ItemForm;
use crate::rng::Seed;
use crate::sheet::Attributes;
use crate::spot::Spot;

fn design(design: Design) -> Item {
    let mut rng = Seed::new(3).rng();
    let form = roll_design(&mut rng, design, Size::Medium, None).expect("one");
    let mut item = Item::new(Id::for_test(10), form.family().kind());
    item.form = Some(ItemForm::Ranged(form));
    item
}

/// A blunt weapon made by name (a knobkerrie, an aklys), as a commission.
fn blunt(name: &str) -> Item {
    let mut item = Item::new(Id::for_test(10), crate::item::ItemKind::Club);
    let limits = crate::item_form::Limits::NONE;
    assert!(crate::item_form::give_commission(
        &mut item,
        name,
        Size::Medium,
        &limits
    ));
    item
}

fn ammo(make: AmmoMake) -> AmmoForm {
    let mut rng = Seed::new(3).rng();
    roll_ammo(&mut rng, make.ammo.kind(), Some(make), None).expect("made")
}

fn arrow(head: Head) -> AmmoForm {
    ammo(AmmoMake {
        ammo: Ammo::Arrow,
        head: Some(head),
        damaged: false,
    })
}

fn held(item: &Item) -> HeldLauncher<'_> {
    HeldLauncher::of(item).expect("a launcher")
}

#[test]
fn a_bow_too_heavy_is_slower_to_draw_and_skill_quickens_aim() {
    let bow = design(Design::EnglishLongbow);
    let asked = bow.ranged_strength();
    assert!(draw_ms(&held(&bow), asked / 2) > draw_ms(&held(&bow), asked));
    assert!(aim_ms(100) < aim_ms(0));
    assert_eq!(ms_energy(1000), 4200, "a second at normal speed");
    let crossbow = design(Design::Arbalest);
    let from = Some(AmmoFrom::Belt);
    let timing = shot_timing(&held(&crossbow), 100, 0, from, &[]);
    assert_eq!(timing.draw, 0, "spanned while reloading");
    assert!(timing.reload > 20_000 && timing.cost() > timing.wind_up());
}

impl Item {
    fn ranged_strength(&self) -> u16 {
        let Some(ItemForm::Ranged(form)) = &self.form else {
            panic!("ranged")
        };
        form.strength_asked(self.made.size).expect("draws")
    }
}

#[test]
fn energy_and_harm_follow_the_draw() {
    let longbow = design(Design::EnglishLongbow);
    let strength = longbow.ranged_strength();
    let shot = loose(&held(&longbow), Some(&arrow(Head::Bodkin)), strength).expect("shot");
    let joules = shot.launch.energy / 1000;
    assert!((60..250).contains(&joules), "{joules} J");
    assert!(
        (20_000..80_000).contains(&shot.launch.speed),
        "{} mm/s",
        shot.launch.speed
    );
    let weak = loose(&held(&longbow), Some(&arrow(Head::Bodkin)), strength / 2).expect("shot");
    assert!(weak.shot.harm < shot.shot.harm, "drawn part way");
    let blunt = loose(&held(&longbow), Some(&arrow(Head::Blunt)), strength).expect("shot");
    assert!(blunt.shot.harm < shot.shot.harm);
    let broken = arrow(Head::Bodkin).damage().expect("breaks");
    let worse = loose(&held(&longbow), Some(&broken), strength).expect("shot");
    assert!(worse.shot.harm < shot.shot.harm);
    assert!(loose(&held(&longbow), None, strength).is_none(), "no arrow");
    let fire = loose(&held(&longbow), Some(&arrow(Head::Fire)), strength).expect("shot");
    assert_eq!(fire.shot.fire, FIRE_HARM);
    let flu = loose(&held(&longbow), Some(&arrow(Head::FluFlu)), strength).expect("shot");
    assert_eq!(flu.cap, Some(FLU_FLU_UNITS));
}

#[test]
fn a_blowgun_dart_harms_little_and_a_net_none() {
    let blowgun = design(Design::Blowgun);
    let dart = ammo(AmmoMake {
        ammo: Ammo::BlowgunDart,
        head: None,
        damaged: false,
    });
    let puff = loose(&held(&blowgun), Some(&dart), 100).expect("shot");
    assert!(puff.shot.harm < 1000, "{}", puff.shot.harm);
    let net = design(Design::ThrowingNet);
    let cast = loose(&held(&net), None, 100).expect("thrown");
    assert_eq!(cast.shot.harm, 0, "a net catches, never harms");
    let club = blunt("Knobkerrie");
    let thrown = loose(&held(&club), None, 100).expect("thrown");
    assert!(thrown.shot.harm > 1000 && thrown.launch.range() > 240);
}

#[test]
fn skill_narrows_the_spread_and_broken_arrows_widen_it() {
    let bow = design(Design::Longbow);
    let novice = spread(&held(&bow), 0, 100, 100);
    assert!(spread(&held(&bow), 100, 100, 100) < novice);
    assert!(spread(&held(&bow), 0, 200, 100) < novice, "sharp eyes");
    assert!(spread(&held(&bow), 0, 100, DAMAGED_ACCURACY_PERCENT) > novice);
    let mut rng = Seed::new(8).rng();
    for _ in 0..200 {
        let way = deviate(Heading::EAST, novice, &mut rng);
        assert!(u64::from(way.apart(Heading::EAST)) <= novice);
    }
}

#[test]
fn a_flight_stops_at_a_wall_or_falls_where_its_momentum_ends() {
    let level = Level::test_room();
    let launch = Launch::of_speed(70, 40_000);
    let from = Spot::middle_of((-6, 0));
    let flight = Flight::new(&level, (from, 0), Heading::EAST, &launch, None);
    assert_eq!(flight.ending, Ending::Wall);
    assert!(flight.to.x < Spot::middle_of((-2, 0)).x);
    let short = Flight::new(&level, (from, 0), Heading::WEST, &launch, Some(100));
    assert_eq!((short.ending, short.length), (Ending::Floor, 100));
    let way = Flight::new(
        &level,
        (Spot::middle_of((0, 0)), 0),
        Heading::EAST,
        &launch,
        None,
    );
    let body = |x| Body {
        at: Spot::middle_of((x, 0)),
        height: 0,
        size: Size::Medium,
        high: false,
        swims: false,
    };
    let bodies = [body(0), body(5), body(3)];
    let met = way.first_met(&bodies, Some(0));
    assert_eq!(
        met.map(|(_, index)| index),
        Some(2),
        "the nearer in the way"
    );
}

#[test]
fn stones_never_break_clay_shatters_and_arrows_break_most_on_walls() {
    let mut rng = Seed::new(5).rng();
    let stone = ammo(AmmoMake {
        ammo: Ammo::SlingStone,
        head: None,
        damaged: false,
    });
    let clay = AmmoForm {
        make: AmmoMake {
            ammo: Ammo::ClayShot,
            ..stone.make
        },
        ..stone
    };
    assert_eq!(after_stop(&stone, Stop::Wall, &mut rng), Some(stone));
    assert_eq!(after_stop(&clay, Stop::Armour, &mut rng), None);
    assert_eq!(after_stop(&clay, Stop::Floor, &mut rng), Some(clay));
    let broken_on = |stop, rng: &mut crate::rng::Rng| {
        (0..400)
            .filter(|_| after_stop(&arrow(Head::Bodkin), stop, rng) != Some(arrow(Head::Bodkin)))
            .count()
    };
    let (wall, floor) = (
        broken_on(Stop::Wall, &mut rng),
        broken_on(Stop::Floor, &mut rng),
    );
    assert!(wall > floor * 3 && floor > 0, "{wall} {floor}");
}

/// A human holding `weapon` (2), with `extra` (3) in the pack.
fn holding(weapon: Item, extra: Option<Item>) -> Inventory {
    let mut inventory = Inventory {
        creature: CreatureKind::Human,
        size: (20, 20),
        ..Inventory::default()
    };
    let weapon = Item {
        id: Id::for_test(2),
        ..weapon
    };
    let items = std::iter::once(weapon).chain(extra.map(|item| Item {
        id: Id::for_test(3),
        ..item
    }));
    for item in items {
        inventory
            .give(item, StackLimits::NONE, &mut crate::id::stand_ins())
            .expect("room");
    }
    inventory.wear(Id::for_test(2)).expect("held");
    inventory
}

#[test]
fn ranged_attack_is_learned_on_holding_one_and_needs_its_ammunition() {
    let bow = design(Design::Longbow);
    let unarmed = Inventory {
        creature: CreatureKind::Human,
        ..Inventory::default()
    };
    let mut learned = Learned::default();
    assert!(!learned.learn_from(&unarmed));
    let bare = holding(bow.clone(), None);
    assert!(learned.learn_from(&bare) && learned.knows(Ability::RangedAttack));
    assert!(!Ability::RangedAttack.has_tool(&bare), "no arrows");
    let mut arrows = Item::new(Id::for_test(3), crate::item::ItemKind::Arrow);
    arrows.form = Some(ItemForm::Ammo(arrow(Head::Broadhead)));
    let armed = holding(bow, Some(arrows));
    assert!(Ability::RangedAttack.has_tool(&armed));
    let club = holding(blunt("Knobkerrie"), None);
    assert!(Ability::RangedAttack.has_tool(&club), "thrown itself");
    assert!(Ability::RangedAttack.harms() && Ability::RangedAttack.is_active());
}

#[test]
fn a_shot_from_behind_never_lands_on_the_face_and_fire_adds_a_little() {
    let attributes = Attributes::all(100);
    let fighter = || {
        let wielded = Wielded {
            main: Weapon::UNARMED,
            off: None,
            shield: None,
            slung: None,
        };
        Fighter::mob(CreatureKind::Human, &attributes, wielded, &[], Guard::NONE)
    };
    let (shooter, target) = (fighter(), fighter());
    let bow = design(Design::Longbow);
    let fire = loose(&held(&bow), Some(&arrow(Head::Fire)), 100).expect("shot");
    let (at, behind) = (Spot::middle_of((0, 0)), Spot::middle_of((-4, 0)));
    let mut rng = Seed::new(6).rng();
    for _ in 0..200 {
        let place = ((behind, at, Heading::EAST), false);
        let hit = shooter.shot_harm(&fire.shot, &target, place, &mut rng);
        let part = hit.hit.struck.expect("a place").part;
        assert!(
            !matches!(part, PartKind::Face | PartKind::Chest),
            "{part:?}"
        );
        assert_eq!(hit.fire.0 as u64, FIRE_HARM);
        assert!(hit.hit.harm.0 > 0 && !hit.armour);
    }
}

#[test]
fn a_shot_reaches_only_with_something_to_shoot_and_no_wall_between() {
    let bow = design(Design::Longbow);
    let strength = bow.ranged_strength();
    assert_eq!(shot_range(&holding(bow.clone(), None), strength), None);
    let mut arrows = Item::new(Id::for_test(3), crate::item::ItemKind::Arrow);
    arrows.form = Some(ItemForm::Ammo(arrow(Head::Bodkin)));
    let range = shot_range(&holding(bow, Some(arrows.clone())), strength).expect("arrows");
    assert!(range > 1000 && range <= MAX_FLIGHT_UNITS, "{range}");
    arrows.form = Some(ItemForm::Ammo(arrow(Head::FluFlu)));
    let flu_flu = shot_range(&holding(design(Design::Longbow), Some(arrows)), strength);
    assert_eq!(flu_flu, Some(FLU_FLU_UNITS.min(range)));
    let club = holding(blunt("Knobkerrie"), None);
    assert!(shot_range(&club, 50).is_some(), "thrown itself");
    // The test room's wall stands at x = -2, from y = -1 to 1.
    let level = Level::test_room();
    let clear = (Spot::middle_of((-6, -3)), Spot::middle_of((4, -3)));
    assert!(clear_shot(&level, clear.0, clear.1));
    let walled = (Spot::middle_of((-6, 0)), Spot::middle_of((4, 0)));
    assert!(!clear_shot(&level, walled.0, walled.1));
}

#[test]
fn throwing_clubs_are_blunt_clubs_swung_and_thrown() {
    let club = blunt("Knobkerrie");
    let thrown = held(&club);
    assert_eq!(
        thrown.family(),
        Family::Club,
        "a club's timing and accuracy"
    );
    assert_eq!(
        thrown.skill(),
        crate::skill::SkillId::find("combat/ranged/thrown/club")
    );
    assert!(thrown.ranged().is_none() && !thrown.shoots());
    let Some(ItemForm::Blunt(form)) = &club.form else {
        panic!("blunt");
    };
    let split = thrown.launcher.thrown_split().expect("thrown");
    assert_eq!(split, crate::combat::Split::of_blunt(form));
    assert!(Weapon::of(&club).is_some(), "swung with Attack too");
    let rope_dart = held_blunt("Rope Dart");
    assert_eq!(
        rope_dart,
        crate::skill::SkillId::find("combat/ranged/thrown/dart")
    );
    assert!(
        HeldLauncher::of(&blunt("Truncheon")).is_none(),
        "only those made to be thrown"
    );
}

fn held_blunt(name: &str) -> Option<crate::skill::SkillId> {
    HeldLauncher::of(&blunt(name)).and_then(|held| held.skill())
}

#[test]
fn fog_hides_a_target_but_stops_no_shot() {
    let mut level = Level::test_room();
    let (from, to) = (Spot::middle_of((-6, -3)), Spot::middle_of((4, -3)));
    level.set_spell_fog(-1, -3, crate::fog::STEAM);
    assert!(!clear_shot(&level, from, to), "nothing to aim at");
    assert_eq!(crate::spell::line::wall_stop(&level, from, to), to);
    // A wall still does.
    let (from, to) = (Spot::middle_of((-6, 0)), Spot::middle_of((4, 0)));
    assert_ne!(crate::spell::line::wall_stop(&level, from, to), to);
}
