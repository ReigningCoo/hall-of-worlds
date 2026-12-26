//! What inscriptions last, against the owner's table.

use super::*;
use crate::item::Quality;
use crate::material::Material;

const MINUTE: u64 = 60;
const DAY: u64 = 24 * 60 * MINUTE;

const MITHRIL: Medium = Medium::Metal(Material::Mithril);
const STEEL: Medium = Medium::Metal(Material::Steel);

fn backing(medium: Medium) -> Backing {
    Backing::new(medium, None)
}

/// A sentence of this many runes, written this many times.
fn reading(runes: usize, sets: usize) -> Reading {
    let sentence = [Thing::Mann, Thing::Cen, Thing::Gar].map(Word::Thing);
    let (rad, os) = (Word::Doing(Doing::Rad), Word::Doing(Doing::Os));
    let words = [sentence[0], rad, sentence[1], sentence[2], os];
    let set: Vec<Mark> = (words[..runes].iter())
        .map(|word| Mark::Rune(word.rune()))
        .collect();
    read(&vec![set; sets].join(&Mark::DoubleSpace)).unwrap()
}

#[test]
fn each_material_lasts_as_the_table_says() {
    let life = |medium| backing(medium).life().seconds();
    assert_eq!(life(Medium::Dirt), 7 * MINUTE + 12);
    assert_eq!(life(Medium::Paper), 2 * DAY);
    assert_eq!(life(Medium::Wood), 12 * DAY + DAY / 2);
    assert_eq!(life(Medium::ScratchedStone), 72 * DAY / 20);
    assert_eq!(life(Medium::CutStone), 72 * DAY);
    assert_eq!(life(STEEL), 200 * DAY);
    assert_eq!(life(MITHRIL), 450 * DAY);
}

#[test]
fn three_runes_work_as_often_as_the_table_says() {
    // How often after waiting a day first, as the last use may overrun.
    let uses = |medium| {
        let mut life = backing(medium).life();
        let strain = reading(3, 1).strain();
        let at_once = life.uses(strain);
        life.age(DAY);
        (at_once, life.uses(strain))
    };
    assert_eq!(uses(Medium::Dirt), (1, 0));
    assert_eq!(uses(Medium::Paper), (1, 1));
    assert_eq!(uses(Medium::Wood), (7, 6));
    assert_eq!(uses(Medium::ScratchedStone), (2, 2));
    assert_eq!(uses(Medium::CutStone), (36, 36));
    assert_eq!(uses(STEEL), (100, 100));
    assert_eq!(uses(MITHRIL), (225, 225));
}

#[test]
fn better_things_last_longer() {
    let steel = |quality| Backing::new(STEEL, quality).life().seconds();
    assert_eq!(steel(Some(Quality::Common)), steel(None));
    assert_eq!(steel(Some(Quality::Artifact)), 350 * DAY);
    assert_eq!(steel(Some(Quality::Poor)), 170 * DAY);
}

#[test]
fn inlay_multiplies_life_and_uses_in_stone_and_metal_alone() {
    let strain = reading(3, 1).strain();
    for (inlay, times) in Inlay::ALL.into_iter().zip([10, 20, 50, 100]) {
        assert_eq!(Inlay::of(inlay.metal()), Some(inlay));
        for medium in [Medium::CutStone, MITHRIL] {
            let plain = backing(medium);
            let inlaid = plain.inlaid(inlay).unwrap();
            assert_eq!(inlaid.inlay(), Some(inlay));
            assert_eq!(
                inlaid.life().seconds(),
                times * plain.life().seconds(),
                "{inlay:?}"
            );
            assert_eq!(
                inlaid.life().uses(strain),
                times * plain.life().uses(strain)
            );
        }
        for medium in [
            Medium::Dirt,
            Medium::Paper,
            Medium::Wood,
            Medium::ScratchedStone,
        ] {
            assert_eq!(backing(medium).inlaid(inlay), None, "{medium:?}");
        }
    }
    assert_eq!(Inlay::of(Material::Lead), None);
}

#[test]
fn strain_grows_with_runes_and_with_sets() {
    let cost = |runes, sets| reading(runes, sets).strain().seconds();
    assert_eq!(cost(3, 1), 2 * DAY);
    assert_eq!(cost(1, 1), 2 * DAY / 3);
    assert_eq!(cost(5, 1), 10 * DAY / 3);
    assert_eq!(cost(3, 5), 10 * DAY);
}

#[test]
fn a_life_ends_by_waiting_or_by_its_last_use() {
    let strain = reading(3, 1).strain();
    let mut dirt = backing(Medium::Dirt).life();
    assert!(dirt.work(strain), "once, though it costs more than it has");
    assert!(dirt.is_over());
    assert!(!dirt.work(strain));
    let mut paper = backing(Medium::Paper).life();
    paper.age(2 * DAY - 1);
    assert!(!paper.is_over());
    paper.age(5);
    assert!(paper.is_over());
}

#[test]
fn a_weak_material_breaks_under_repeats() {
    let holds = |medium, runes, sets| backing(medium).holds(&reading(runes, sets));
    for medium in [Medium::Dirt, Medium::Paper, Medium::ScratchedStone] {
        assert!(holds(medium, 5, 1), "{medium:?}: one set always holds");
        assert!(!holds(medium, 5, 2), "{medium:?}");
    }
    assert!(holds(Medium::Paper, 1, 3));
    assert!(holds(Medium::Wood, 5, 3) && !holds(Medium::Wood, 5, 4));
    assert!(holds(Medium::CutStone, 5, 5));
}

#[test]
fn only_wood_metal_and_parchment_can_be_written_in() {
    assert_eq!(Medium::of(Material::Parchment), Some(Medium::Paper));
    assert_eq!(Medium::of(Material::Oak), Some(Medium::Wood));
    assert_eq!(Medium::of(Material::Mithril), Some(MITHRIL));
    for material in [Material::Leather, Material::Linen, Material::Ruby] {
        assert_eq!(Medium::of(material), None, "{material:?}");
    }
}
