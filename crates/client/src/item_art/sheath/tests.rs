//! Sheaths' models: built for every holder, hung at the hips of a person.

use shared::body::Layout;
use shared::creature::CreatureKind;
use shared::material::Material;
use shared::sheath::{Hanger, SheathForm};

use super::*;

fn form(hanger: Hanger, fittings: Option<Material>) -> SheathForm {
    SheathForm {
        hanger,
        length: 800,
        leather: Material::Leather,
        wood: None,
        fittings,
    }
}

#[test]
fn every_holder_has_a_model() {
    for hanger in Hanger::ALL {
        for fittings in [None, Some(Material::Brass)] {
            let model = build(&form(hanger, fittings));
            assert!(model.triangles.iter().any(|t| !t.is_empty()), "{hanger:?}");
        }
    }
}

#[test]
fn two_hang_at_either_hip_and_a_third_not_at_all() {
    let layout = Layout::of(CreatureKind::Human).expect("a person");
    let look = |hanger| Look::Sheath(SheathLook::new(form(hanger, None), None));
    let one = hung_on(&layout, &[look(Hanger::Scabbard)]);
    let two = hung_on(&layout, &[look(Hanger::Scabbard), look(Hanger::Sheath)]);
    let three = hung_on(
        &layout,
        &[
            look(Hanger::Scabbard),
            look(Hanger::Sheath),
            look(Hanger::Frog),
        ],
    );
    assert!(!one.is_empty() && two.len() > one.len());
    assert_eq!(two.len(), three.len());
    // The first on the left (+x), below the waist and beside it.
    let waist = layout.spine.at(layout.spine.waist.along);
    let points = one.iter().flat_map(|(t, _)| t.iter().flatten());
    let (left, low) = points.fold((f32::MAX, f32::MAX), |(x, y), p| (x.min(p.x), y.min(p.y)));
    assert!(left > waist[0] as f32, "at the left hip");
    assert!(low < waist[1] as f32 - 500.0, "hanging down");
}

/// Every holder's picture is drawn inside its cells, with room for its edge.
#[test]
fn every_picture_stays_inside_its_cells() {
    use crate::item_art::ranged::fit::{fitted, inside};
    for hanger in Hanger::ALL {
        for length in hanger.lengths() {
            for fittings in [None, Some(Material::Iron)] {
                let form = SheathForm {
                    length,
                    wood: (hanger != Hanger::Frog).then_some(Material::Poplar),
                    ..form(hanger, fittings)
                };
                let look = SheathLook::new(form, None);
                let fit = match hanger {
                    Hanger::Frog => Fit::Even,
                    _ => Fit::Long,
                };
                let placed = fitted(&build(&form), look.cells, fit);
                assert!(!placed.is_empty(), "{form:?} draws nothing");
                assert!(inside(&placed, look.cells), "{form:?} past its picture");
            }
        }
    }
}

/// A sword in its scabbard (leatherwork plan PR 2): its hilt drawn over the
/// throat, its blade hidden, beside the scabbard at the hip.
#[test]
fn a_sheathed_sword_shows_its_hilt_at_the_hip() {
    use shared::id::Id;
    use shared::item::{Item, ItemKind, Quality};
    use shared::item_form::{RollRequest, give_form_to};
    use shared::rng::Seed;
    let layout = Layout::of(CreatureKind::Human).expect("a person");
    let mut sword = Item::new(Id::for_test(2), ItemKind::Sword);
    sword.quality = Some(Quality::Common);
    give_form_to(
        &mut sword,
        None,
        Seed::new(7),
        &RollRequest::NONE,
        &mut shared::id::stand_ins(),
    )
    .expect("rolls");
    let weapon = crate::item_art::look_of(&sword).expect("a look");
    let scabbard = Look::Sheath(SheathLook::new(form(Hanger::Scabbard, None), None));
    let alone = hung_on(&layout, std::slice::from_ref(&scabbard));
    let with = hung_on(
        &layout,
        &[scabbard, Look::Sheathed(Box::new(weapon.clone()))],
    );
    assert!(with.len() > alone.len(), "the hilt is drawn");
    // Only what is out of the throat: nothing far below the waist.
    let hilt = with[alone.len()..]
        .iter()
        .flat_map(|(t, _)| t.iter().flatten());
    let waist = layout.spine.at(layout.spine.waist.along)[1] as f32;
    assert!(hilt.fold(f32::MAX, |low, p| low.min(p.y)) > waist - 50.0);
    // Never in a hand as well.
    assert!(crate::item_art::held::held_of(&Look::Sheathed(Box::new(weapon))).is_none());
}
