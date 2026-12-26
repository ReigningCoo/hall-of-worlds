use super::*;
use crate::armour::Construction;
use crate::bonus::Raised;
use crate::creature::CreatureKind;
use crate::facing::Heading;
use crate::hit_location::PartKind;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, ItemOrder, make_item};
use crate::material::Material;
use crate::rng::Seed;
use crate::sheet::Attributes;
use crate::skill::Skills;
use crate::spot::Spot;

#[test]
fn aim_is_weapon_skill_against_defence() {
    assert_eq!(aim(0, 0), 0);
    assert_eq!(aim(100, 0), 1000);
    assert_eq!(aim(100, 100), 500);
    assert_eq!(aim(50, 50), 333);
    assert_eq!(aim(0, 100), 0);
}

fn counts(shares: &[u32], vulnerable: &[u64], aim: u64) -> Vec<u32> {
    let mut rng = Seed::new(4).rng();
    let mut counts = vec![0; shares.len()];
    for _ in 0..10_000 {
        counts[choose_place(shares, vulnerable, aim, &mut rng)] += 1;
    }
    counts
}

#[test]
fn unaimed_blows_land_by_size_and_a_master_at_most_a_third_on_the_best() {
    let shares = [500, 300, 150, 50];
    let vulnerable = [500, 1100, 1500, 700];
    let blind = counts(&shares, &vulnerable, 0);
    assert!((4_700..5_300).contains(&blind[0]), "{blind:?}");
    assert!((350..650).contains(&blind[3]), "{blind:?}");
    let master = counts(&shares, &vulnerable, 1000);
    // The head (most vulnerable) about a third, not all.
    assert!((3_000..3_700).contains(&master[2]), "{master:?}");
    // The rest leans to the vulnerable: the chest now beats the big limb.
    assert!(master[1] > master[0], "{master:?}");
}

#[test]
fn a_master_picks_the_type_that_harms_most() {
    let split = Split::new(600, 300, 100);
    let mut rng = Seed::new(5).rng();
    for _ in 0..200 {
        let kind = choose_type(&split, DamageType::Blunt, 1000, &mut rng);
        assert_eq!(kind, DamageType::Blunt);
    }
    let blunt = (0..10_000)
        .filter(|_| choose_type(&split, DamageType::Blunt, 0, &mut rng) == DamageType::Blunt)
        .count();
    assert!((800..1_200).contains(&blunt), "{blunt}");
}

fn plate() -> Item {
    let mut item = make_item(
        &ItemOrder::plain(ItemKind::TorsoArmour, Quality::Common),
        CreatureKind::Human,
        Id::for_test(1),
        Seed::new(3),
        None,
        &mut || Id::for_test(2),
    );
    let Some(ItemForm::Torso(form)) = item.form.as_mut() else {
        panic!("torso armour has a torso form");
    };
    form.construction = Construction::Plate;
    form.material = Material::Steel;
    form.back = true;
    item
}

fn sword() -> Weapon {
    Weapon {
        family: Some(WeaponType::Blade(crate::blade::Family::Sword)),
        grams: 1200,
        length_mm: 1000,
        quality: Quality::Common,
        metal_tier: 2,
        pattern: None,
        skill: None,
        split: Split::new(600, 300, 100),
        natural: None,
        loudness: crate::noise::Loudness::Ordinary,
        hidden: None,
        wear: WeaponWear::BARE,
    }
}

fn fighter<'a>(attributes: &'a Attributes, skills: &'a Skills, worn: &'a [Item]) -> Fighter<'a> {
    Fighter {
        form: None,
        kind: CreatureKind::Human,
        attributes,
        skills: Some(skills),
        raised: Raised::default(),
        wielded: Wielded {
            main: sword(),
            off: None,
            shield: None,
            slung: None,
        },
        guard: Guard::NONE,
        worn,
    }
}

#[test]
fn blows_land_on_places_and_armour_takes_its_share() {
    let attributes = Attributes::all(100);
    let skills = Skills::default();
    let worn = [plate()];
    let bare = fighter(&attributes, &skills, &[]);
    let armoured = fighter(&attributes, &skills, &worn);
    let attacker = fighter(&attributes, &skills, &[]);
    let placed = Placed {
        attacker: Body {
            at: Spot::middle_of((0, 0)),
            height: 0,
            size: crate::creature::Size::Medium,
            high: false,
            swims: false,
        },
        target: Body {
            at: Spot::middle_of((1, 0)),
            height: 0,
            size: crate::creature::Size::Medium,
            high: false,
            swims: false,
        },
        heading: Heading::WEST,
    };
    let swing = attacker.swing(0);
    let (mut on_bare, mut on_plate, mut chest) = (0u64, 0u64, 0);
    for seed in 0..400 {
        let hit = attacker.harm(&swing, &bare, Some(&placed), &mut Seed::new(seed).rng());
        let struck = hit.struck.expect("a person has places");
        chest += u32::from(struck.part == PartKind::Chest);
        on_bare += u64::from(hit.harm.0);
        let hit = attacker.harm(&swing, &armoured, Some(&placed), &mut Seed::new(seed).rng());
        on_plate += u64::from(hit.harm.0);
    }
    assert!(chest > 0, "some blows land on the chest");
    assert!(on_plate < on_bare, "{on_plate} against {on_bare}");
}
