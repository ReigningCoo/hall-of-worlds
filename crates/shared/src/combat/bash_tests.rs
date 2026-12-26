//! Bash (shields plan PR 7): a blow with the shield held.

use super::*;
use crate::ability::{Ability, Learned};
use crate::bonus::Raised;
use crate::creature::{CreatureKind, Size};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::{ItemForm, ItemOrder, make_item};
use crate::rng::Seed;
use crate::sheet::{Attributes, Sheet};
use crate::shield::{Boss, Extra};
use crate::skill::Skills;

fn shield(grams: u32, bash: Split) -> HeldShield {
    HeldShield {
        id: Id::for_test(1),
        family: crate::shield::Family::Round,
        grams,
        quality: Quality::Common,
        size: Size::Medium,
        face_cm2: 4500,
        bash,
        hardness: 100,
        working: 1000,
    }
}

fn fighter<'a>(
    attributes: &'a Attributes,
    skills: &'a Skills,
    shield: Option<HeldShield>,
) -> Fighter<'a> {
    Fighter {
        form: None,
        kind: CreatureKind::Human,
        attributes,
        skills: Some(skills),
        raised: Raised::default(),
        wielded: Wielded {
            main: Weapon::UNARMED,
            off: None,
            shield,
            slung: None,
        },
        guard: Guard::NONE,
        worn: &[],
    }
}

fn luck() -> crate::rng::Rng {
    Seed::new(7).rng()
}

#[test]
fn no_shield_no_bash() {
    let (attributes, skills) = (Attributes::all(100), Skills::default());
    let bare = fighter(&attributes, &skills, None);
    assert!(bare.bash().is_none());
    assert_eq!(bare.bash_harm(&bare, None, &mut luck()).harm.0, 0);
}

#[test]
fn harm_runs_from_a_fist_to_a_club_by_weight() {
    let light = shield(0, Split::BLUNT);
    let heavy = shield(BASH_HEAVY_GRAMS * 2, Split::BLUNT);
    assert_eq!(bash_harm_per_mille(&light), 1000);
    assert_eq!(bash_harm_per_mille(&heavy), BASH_CLUB_HARM);
    let middle = bash_harm_per_mille(&shield(BASH_HEAVY_GRAMS / 2, Split::BLUNT));
    assert!(1000 < middle && middle < BASH_CLUB_HARM);
}

#[test]
fn a_heavier_shield_bashes_slower_and_harder() {
    let (attributes, skills) = (Attributes::all(100), Skills::default());
    let buckler = fighter(&attributes, &skills, Some(shield(1000, Split::BLUNT)));
    let tower = fighter(&attributes, &skills, Some(shield(8000, Split::BLUNT)));
    let punch = buckler.swing(0);
    let light = buckler.bash().unwrap();
    let heavy = tower.bash().unwrap();
    assert!(light.cost > punch.cost && heavy.cost > light.cost);
    assert_eq!(light.wind_up, wind_up(light.cost));
    // Unarmed: the Unarmed skill, a fist's reach.
    assert_eq!(light.weapon.reach(), 0);
    assert_eq!(
        light.weapon.attack_skill(CreatureKind::Human),
        Weapon::UNARMED.attack_skill(CreatureKind::Human)
    );
    let target = fighter(&attributes, &skills, None);
    let (mut weak, mut strong) = (0, 0);
    for _ in 0..50 {
        weak += buckler.bash_harm(&target, None, &mut luck()).harm.0;
        strong += tower.bash_harm(&target, None, &mut luck()).harm.0;
    }
    assert!(strong > weak);
}

#[test]
fn sharp_parts_add_stab() {
    let mut form = match make_shield(1).form {
        Some(ItemForm::Shield(form)) => form,
        _ => panic!("a shield"),
    };
    form.boss = Boss::Domed;
    form.extras = crate::shield::Extras::NONE;
    assert_eq!(form.bash_split(), Split::BLUNT);
    form.boss = Boss::Spiked;
    assert_eq!(form.bash_split().stab, crate::shield::SPIKED_BOSS_STAB);
    form.extras = form.extras.with(Extra::Point).with(Extra::Prongs);
    form.extras = form.extras.with(Extra::Horns).with(Extra::Spike);
    let split = form.bash_split();
    assert_eq!(split.stab, crate::shield::MOST_BASH_STAB);
    assert_eq!(split.cut, 0);
}

fn make_shield(n: u128) -> Item {
    let order = ItemOrder::plain(ItemKind::Shield, Quality::Common);
    let mut new_id = || Id::for_test(1000 + n);
    make_item(
        &order,
        CreatureKind::Human,
        Id::for_test(n),
        Seed::new(n as u64),
        None,
        &mut new_id,
    )
}

#[test]
fn bash_is_learned_on_holding_a_shield_and_needs_one_held() {
    let mut carried = Inventory {
        creature: CreatureKind::Human,
        size: (40, 40),
        ..Inventory::default()
    };
    let stand_ins = &mut crate::id::stand_ins();
    carried
        .give(make_shield(1), StackLimits::NONE, stand_ins)
        .unwrap();
    let mut learned = Learned::default();
    assert!(!learned.learn_from(&carried));
    assert!(!Ability::Bash.has_tool(&carried));
    carried.wear(Id::for_test(1)).unwrap();
    assert!(carried.held_shield().is_some());
    assert!(learned.learn_from(&carried));
    assert!(learned.knows(Ability::Bash));
    let mut sheet = Sheet::new(CreatureKind::Human);
    sheet.abilities = learned;
    assert!(Ability::Bash.can_use(&carried, &sheet));
    assert!(Ability::Bash.harms() && Ability::Bash.can_be_automatic());
}
