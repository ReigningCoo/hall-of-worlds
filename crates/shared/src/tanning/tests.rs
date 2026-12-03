//! Tanning's rules (leatherwork plan PR 3).

use super::*;
use crate::butchery::{ButcheredForm, Piece};
use crate::craft::CERTAIN;
use crate::crafting_bench::Craft;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::potion::{BottleForm, Liquid, Oil};
use crate::shop::sells;
use crate::site::BuildingKind;
use crate::skill::{SkillId, Skills};
use crate::stock::Stock;

fn part(animal: &str, piece: Piece, grams: u32, quality: Quality) -> Item {
    let mut item = Item::new(Id::for_test(1), ItemKind::AnimalPart);
    item.quality = Some(quality);
    item.form = Some(ItemForm::Butchered(ButcheredForm {
        animal: animal.to_owned(),
        piece,
        name: "hide".to_owned(),
        grams,
    }));
    item
}

fn hide(animal: &str, grams: u32) -> Item {
    part(animal, Piece::Hide, grams, Quality::Common)
}

fn many(kind: ItemKind, count: u32) -> Item {
    let mut item = Item::new(Id::for_test(2), kind);
    item.count = count;
    item
}

fn oil(count: u32) -> Item {
    let mut item = Item::new(Id::for_test(3), ItemKind::Bottle);
    item.form = Some(ItemForm::Bottle(BottleForm::new(
        Some(Liquid::Oil(Oil::Neutral)),
        0,
    )));
    item.count = count;
    item
}

fn check(hide: &Item, agents: &[&Item], parchment: bool) -> Result<TanChecked, TanRefused> {
    Tanning {
        hide,
        agents,
        parchment,
        rotten: false,
    }
    .check()
}

fn tannage_of(hide: &Item, agents: &[&Item], parchment: bool) -> Result<Material, TanRefused> {
    check(hide, agents, parchment).map(|checked| checked.tannage)
}

#[test]
fn what_goes_in_decides_the_tannage() {
    let cow = hide("cattle", 1000);
    let sheep = hide("sheep", 1000);
    let bark = many(ItemKind::Tanbark, 10);
    let alum = many(ItemKind::Alum, 10);
    let salt = many(ItemKind::Salt, 100);
    let flour = many(ItemKind::Flour, 10);
    let egg = many(ItemKind::Egg, 2);
    let ash = many(ItemKind::Ash, 10);
    let brain = part("cattle", Piece::Organ("brain".into()), 300, Quality::Common);
    let fat = part("cattle", Piece::Fat("tallow".into()), 300, Quality::Common);
    let bottle = oil(1);
    assert_eq!(tannage_of(&cow, &[&bark], false), Ok(Material::Leather));
    let suede = [&alum, &salt, &flour, &egg];
    assert_eq!(tannage_of(&cow, &suede, false), Ok(Material::Suede));
    assert_eq!(
        tannage_of(&cow, &[&brain], false),
        Ok(Material::BuffLeather)
    );
    assert_eq!(
        tannage_of(&cow, &[&bottle], false),
        Ok(Material::BuffLeather)
    );
    assert_eq!(tannage_of(&cow, &[&fat], false), Ok(Material::BuffLeather));
    assert_eq!(tannage_of(&sheep, &[&alum], false), Ok(Material::Fur));
    assert_eq!(tannage_of(&cow, &[&alum], false), Err(TanRefused::NotPelt));
    assert_eq!(tannage_of(&cow, &[&ash], false), Ok(Material::Rawhide));
    assert_eq!(tannage_of(&cow, &[&ash], true), Ok(Material::Parchment));
    assert_eq!(tannage_of(&sheep, &[&bark], false), Ok(Material::Leather));
    assert_eq!(
        tannage_of(&cow, &[&bark, &alum], false),
        Err(TanRefused::Mixture)
    );
    assert_eq!(tannage_of(&cow, &[&bark], true), Err(TanRefused::Mixture));
    assert_eq!(tannage_of(&cow, &[], false), Err(TanRefused::Mixture));
}

#[test]
fn only_an_unrotted_hide_with_agents() {
    let bark = many(ItemKind::Tanbark, 10);
    let meat = part("cattle", Piece::Meat, 1000, Quality::Common);
    assert_eq!(check(&meat, &[&bark], false), Err(TanRefused::NotHide));
    assert_eq!(check(&bark, &[&bark], false), Err(TanRefused::NotHide));
    let cow = hide("cattle", 1000);
    let rotten = Tanning {
        hide: &cow,
        agents: &[&bark],
        parchment: false,
        rotten: true,
    };
    assert_eq!(rotten.check(), Err(TanRefused::Rotten));
    let pan = many(ItemKind::Pan, 1);
    assert_eq!(
        check(&cow, &[&bark, &pan], false),
        Err(TanRefused::NotAgent(1))
    );
    assert!(!hide_rotten(HIDE_SECONDS - 1));
    assert!(hide_rotten(HIDE_SECONDS));
}

const HIDE_SECONDS: u64 = crate::livestock::HIDE_ROTS_AFTER_SECONDS;

#[test]
fn just_enough_is_taken_by_the_hide_s_weight() {
    // 10 kg of hide needs 5 kg of bark: 20 strips.
    let cow = hide("cattle", 10_000);
    let few = many(ItemKind::Tanbark, 19);
    assert_eq!(
        check(&cow, &[&few], false),
        Err(TanRefused::TooLittle(Agent::Tanbark))
    );
    let more = many(ItemKind::Tanbark, 12);
    let checked = check(&cow, &[&few, &more], false).expect("enough between them");
    let taken = [
        Taken {
            index: 0,
            count: 19,
        },
        Taken { index: 1, count: 1 },
    ];
    assert_eq!(checked.taken, taken);
    // A brain is taken whole, however big; a bottle of oil gives 100 g.
    let brain = part("cattle", Piece::Organ("brain".into()), 400, Quality::Common);
    let checked = check(&cow, &[&brain], false).expect("a brain's worth");
    assert_eq!(checked.taken, [Taken { index: 0, count: 1 }]);
    let bottles = oil(9);
    let checked = check(&cow, &[&bottles], false).expect("500 g of oil");
    assert_eq!(checked.taken, [Taken { index: 0, count: 5 }]);
}

#[test]
fn leather_weighs_less_and_waits_by_tannage() {
    let cow = hide("cattle", 10_000);
    let bark = many(ItemKind::Tanbark, 40);
    let checked = check(&cow, &[&bark], false).expect("tans");
    assert_eq!(checked.grams, 5_000);
    assert_eq!(checked.wait, 3 * 24 * HOUR_MINUTES);
    assert_eq!(checked.hide.animal, "cattle");
    assert_eq!(wait_minutes(Material::Suede), 24 * HOUR_MINUTES);
    assert_eq!(wait_minutes(Material::Fur), 24 * HOUR_MINUTES);
    assert_eq!(wait_minutes(Material::BuffLeather), 12 * HOUR_MINUTES);
    assert_eq!(wait_minutes(Material::Rawhide), 6 * HOUR_MINUTES);
    assert_eq!(wait_minutes(Material::Parchment), 6 * HOUR_MINUTES);
    for tannage in Stock::Leather.materials() {
        assert!((1..100).contains(&yield_percent(tannage)), "{tannage:?}");
    }
}

fn skilled(leatherwork: u32, tanning: u32) -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(LEATHERWORK).unwrap(), leatherwork);
    skills.set_percent(SkillId::find(TANNING).unwrap(), tanning);
    skills
}

#[test]
fn tanning_raises_the_quality() {
    // One step is within anyone's steps (`craft::steps_allowed`): tanning
    // always takes; skill shows in the quality.
    let novice = plan_tanning(Quality::Common, &Skills::default());
    assert_eq!(novice.chance, CERTAIN);
    assert_eq!(novice.quality, Quality::Common);
    assert_eq!(novice.history.bench_roots.len(), 1);
    assert_eq!(novice.history.bench_roots[0].0, Craft::Tannery);
    let master = plan_tanning(Quality::Common, &skilled(100, 100));
    assert!(master.chance > CERTAIN, "100% and the skill");
    assert!(master.quality > Quality::Common);
    let poor = plan_tanning(Quality::Poor, &skilled(100, 0));
    assert!(poor.quality <= master.quality);
    assert_eq!(rolled(&master, 0, CERTAIN - 1), Some(master.quality));
    assert_eq!(
        rolled(&novice, CERTAIN - 1, CERTAIN - 1),
        Some(Quality::Common)
    );
}

#[test]
fn a_soaking_hide_gives_its_leather_when_ready() {
    let cow = hide("cattle", 50_000);
    let bark = many(ItemKind::Tanbark, 100);
    let checked = check(&cow, &[&bark], false).expect("tans");
    let soaking = Soaking::start(&checked, Some(Quality::Rare), 100);
    assert!(!soaking.is_ready(100 + checked.wait - 1));
    assert!(soaking.is_ready(100 + checked.wait));
    assert_eq!(soaking.minutes_left(100), checked.wait);
    let mut next = 10;
    let pieces = soaking.leather(None, || {
        next += 1;
        Id::for_test(next)
    });
    let grams: Vec<u32> = pieces.iter().map(|p| p.stock().unwrap().grams).collect();
    assert_eq!(grams, [10_000, 10_000, 5_000]);
    for piece in &pieces {
        let form = piece.stock().unwrap();
        assert_eq!(piece.kind, ItemKind::Leather);
        assert_eq!(piece.quality, Some(Quality::Rare));
        assert_eq!(form.material, Material::Leather);
        assert_eq!(form.source.as_deref(), Some("cattle"));
        assert_eq!(form.name(), "Cow Leather");
    }
    let spoilt = Soaking::start(&checked, None, 100);
    assert!(spoilt.leather(None, || Id::for_test(1)).is_empty());
}

#[test]
fn tanning_is_a_sub_skill_of_leatherwork_and_old_practice_stays() {
    let leatherwork = SkillId::find(LEATHERWORK).expect("leatherwork");
    let tanning = SkillId::find(TANNING).expect("tanning");
    assert_eq!(tanning.parent(), Some(leatherwork));
    let saved = r#"[("crafting/leatherwork", 27000, 27000, 0, 0)]"#;
    let skills: Skills = ron::from_str(saved).expect("reads");
    assert_eq!(skills.practice(leatherwork), 27000);
}

#[test]
fn parchment_is_leather_stock_and_its_goods_are_sold() {
    assert!(Stock::Leather.takes(Material::Parchment));
    for kind in [ItemKind::Tanbark, ItemKind::Alum] {
        let def = kind.def();
        assert!(def.counted && !def.has_quality, "{kind:?}");
        assert!(Agent::of(&many(kind, 1)).is_some());
        let sold = sells(BuildingKind::Leatherworker);
        assert!(sold.iter().any(|&(k, _)| k == kind), "{kind:?}");
    }
    assert_eq!(Craft::Tannery.length(), 3);
    assert!(Craft::Tannery.tools().is_empty());
    assert!(!Craft::Tannery.is_fired());
    assert!(Craft::ALL.contains(&Craft::Tannery));
}

fn soaking(ready: u64) -> Soaking {
    Soaking {
        animal: "cattle".to_owned(),
        tannage: Material::Leather,
        grams: 500,
        quality: Some(Quality::Common),
        ready,
    }
}

#[test]
fn a_town_vat_keeps_each_characters_hides_apart() {
    let (me, you) = (Id::for_test(1), Id::for_test(2));
    let mine = |ready| VatHide {
        owner: Some(me),
        soaking: soaking(ready),
    };
    let mut vat = vec![mine(10), mine(99)];
    vat.push(VatHide {
        owner: Some(you),
        soaking: soaking(10),
    });
    assert_eq!(seen_in(&vat, me).len(), 2);
    assert_eq!(seen_in(&vat, you).len(), 1);
    assert!(has_room(&vat, you));
    vat.extend([mine(1), mine(1)]);
    assert!(!has_room(&vat, me), "{VAT_HIDES} each");
    assert_eq!(take_ready(&mut vat, me, 50).len(), 3, "only my ready ones");
    assert_eq!(seen_in(&vat, me).len(), 1);
    assert_eq!(seen_in(&vat, you).len(), 1);
}

#[test]
fn a_real_vats_hides_are_anyones() {
    let mut vat = vec![VatHide {
        owner: None,
        soaking: soaking(10),
    }];
    assert_eq!(take_ready(&mut vat, Id::for_test(7), 10).len(), 1);
    assert!(vat.is_empty());
}

#[test]
fn a_hide_rots_by_its_worlds_clock() {
    use crate::item::MadeAt;
    use crate::world::WorldId;
    let world = WorldId(uuid::Uuid::from_u128(1));
    let mut cow = hide("cattle", 1000);
    let at = |minute| MadeAt { world, minute };
    assert!(!rotten_at(&cow, &at(0)), "no time kept");
    cow.made_at = Some(at(100));
    assert!(!rotten_at(&cow, &at(100 + 7 * 60 - 1)));
    assert!(rotten_at(&cow, &at(100 + 7 * 60)));
    let elsewhere = MadeAt {
        world: WorldId(uuid::Uuid::from_u128(2)),
        minute: 10_000,
    };
    assert!(!rotten_at(&cow, &elsewhere), "another world's clock");
}
