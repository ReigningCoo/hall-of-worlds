use shared::body::{Layout, Role, Side};
use shared::creature::CreatureKind;
use shared::hit_location::{PartKind, parts_of};

use super::super::BodyPart;
use super::struck_areas;
use crate::common::FlashArea;

fn has(area: &FlashArea, id: u32) -> bool {
    area.parts[(id / 32) as usize] & (1 << (id % 32)) != 0
}

fn area_of(layout: &Layout, part: PartKind, side: Option<Side>) -> FlashArea {
    struck_areas(layout)
        .into_iter()
        .filter(|(kind, on, _)| *kind == part && *on == side)
        .map(|(.., area)| area)
        .reduce(FlashArea::with)
        .expect("the body has the place")
}

#[test]
fn every_place_has_an_area_with_some_bone() {
    for kind in [
        CreatureKind::Human,
        CreatureKind::Wolf,
        CreatureKind::Centaur,
    ] {
        let layout = Layout::at_size(kind).unwrap();
        let areas = struck_areas(&layout);
        assert_eq!(areas.len(), parts_of(&layout).len(), "{kind:?}");
        for (part, _, area) in &areas {
            assert!(
                area.parts.iter().any(|word| *word != 0),
                "{kind:?} {part:?}"
            );
            assert!(area.low[1] <= area.high[1], "{kind:?} {part:?}");
        }
    }
}

#[test]
fn a_persons_left_forearm_is_the_left_arm_below_the_elbow() {
    let layout = Layout::at_size(CreatureKind::Human).unwrap();
    let forearm = area_of(&layout, PartKind::Forearm, Some(Side::Left));
    let upper_arm = area_of(&layout, PartKind::UpperArm, Some(Side::Left));
    let (slot, _) = layout
        .limbs
        .iter()
        .enumerate()
        .find(|(_, limb)| limb.is_some_and(|l| l.role == Role::Arm && l.side == Side::Left))
        .unwrap();
    assert!(has(&forearm, BodyPart::limb(slot, 1)));
    assert!(!has(&forearm, BodyPart::TRUNK));
    assert!(forearm.high[1] <= upper_arm.high[1]);
    assert!(forearm.low[1] < upper_arm.low[1]);
    // Only its own side.
    let left = Side::Left.sign() > 0;
    assert_eq!(forearm.low[0] == 0, left);
    assert_eq!(forearm.high[0] == 0, !left);
}

#[test]
fn a_persons_chest_is_in_front_and_back_behind() {
    let layout = Layout::at_size(CreatureKind::Human).unwrap();
    let chest = area_of(&layout, PartKind::Chest, None);
    let back = area_of(&layout, PartKind::Back, None);
    assert!(has(&chest, BodyPart::TRUNK));
    assert!(chest.low[2] > -1000 && chest.high[2] > 1000);
    assert!(back.high[2] < 1000 && back.low[2] < -1000);
    assert_eq!(chest.low[2], back.high[2]);
}

#[test]
fn a_beasts_breast_is_ahead_of_its_rump() {
    let layout = Layout::at_size(CreatureKind::Wolf).unwrap();
    let breast = area_of(&layout, PartKind::Chest, None);
    let rump = area_of(&layout, PartKind::Rump, None);
    assert!(breast.low[2] > rump.high[2]);
    let face = area_of(&layout, PartKind::Face, None);
    let head = area_of(&layout, PartKind::Head, None);
    assert!(has(&face, BodyPart::HEAD));
    assert_eq!(face.low[2], head.high[2]);
}

#[test]
fn a_taurs_person_is_numbered_past_upper() {
    let layout = Layout::at_size(CreatureKind::Centaur).unwrap();
    let hand = area_of(&layout, PartKind::Hand, Some(Side::Right));
    let ids = (0..128).filter(|id| has(&hand, *id));
    assert!(ids.into_iter().all(|id| id >= BodyPart::UPPER));
    let hind = area_of(&layout, PartKind::HindFoot, Some(Side::Right));
    assert!((0..BodyPart::UPPER).any(|id| has(&hind, id)));
}

#[test]
fn a_blow_on_an_insects_or_a_spiders_head_shows_on_it() {
    for kind in [
        CreatureKind::GiantAnt,
        CreatureKind::GiantBeetle,
        CreatureKind::GiantCentipede,
        CreatureKind::GiantScorpion,
        CreatureKind::GiantSpider,
    ] {
        let layout = Layout::at_size(kind).unwrap();
        let bones = super::super::Bones::of(&layout);
        for place in [PartKind::Head, PartKind::Face] {
            let area = area_of(&layout, place, None);
            let shown = crate::item_art::body::arthropods::body_and_painted(&layout)
                .into_iter()
                .map(|[a, b, c]| (a + b + c) / 3.0)
                .filter(|at| {
                    let inside = (0..3).all(|axis| {
                        (area.low[axis]..=area.high[axis]).contains(&(at[axis] as i32))
                    });
                    inside && has(&area, bones.part_at(*at))
                });
            let shown = shown.count();
            assert!(shown >= 10, "{kind:?} {place:?}: {shown}");
        }
    }
}

#[test]
fn a_blow_on_a_driders_leg_does_not_show_on_its_abdomen() {
    for kind in [CreatureKind::Drider, CreatureKind::ScorpionMan] {
        let layout = Layout::at_size(kind).unwrap();
        let bones = super::super::Bones::of(&layout);
        let trunk = crate::item_art::body::arthropods::trunk_of_shell(&layout);
        let on_legs = (trunk.iter())
            .filter(|[a, b, c]| {
                let part = bones.part_at((*a + *b + *c) / 3.0);
                (BodyPart::limb(0, 0)..BodyPart::TAIL).contains(&part)
            })
            .count();
        assert!(
            on_legs * 10 < trunk.len(),
            "{kind:?}: {on_legs} of {}",
            trunk.len()
        );
    }
}
