use shared::creature::{CreatureKind, Size};
use shared::ranged::{designs, roll_design};
use shared::rng::Seed;

use super::*;
use crate::item_art::RangedLook;

/// Every ranged design held by a person is drawn, near its hand: nothing
/// further from the body's middle than a long weapon reaches.
#[test]
fn every_ranged_weapon_held_by_a_person_is_drawn_by_their_hand() {
    let layout = Layout::of(CreatureKind::Human).expect("a person has a layout");
    for design in designs() {
        let mut rng = Seed::new(1).derive("held").rng();
        let form = roll_design(&mut rng, design, Size::Medium, None).expect("made");
        let look = Look::Ranged {
            ranged: RangedLook {
                form,
                cells: (1, 1),
            },
            quality: None,
        };
        let pieces = held_pieces(&layout, &[look]);
        let corners: Vec<Vec3> = pieces
            .iter()
            .flat_map(|(triangles, _)| triangles.iter().flatten().copied())
            .collect();
        assert!(!corners.is_empty(), "{design:?}");
        let reach = f32::from(form.length) + 1500.0;
        for corner in corners {
            assert!(
                corner.is_finite() && corner.length() < reach,
                "{design:?}: {corner}"
            );
        }
    }
}

/// A lone bow goes in the left hand, a second weapon in the other.
#[test]
fn a_lone_bow_is_held_left_and_a_second_weapon_in_the_other_hand() {
    let layout = Layout::of(CreatureKind::Human).expect("a person has a layout");
    let bow = |seed| {
        let mut rng = Seed::new(seed).derive("held").rng();
        let form = roll_design(
            &mut rng,
            shared::ranged::Design::Longbow,
            Size::Medium,
            None,
        );
        Look::Ranged {
            ranged: RangedLook {
                form: form.expect("made"),
                cells: (1, 7),
            },
            quality: None,
        }
    };
    let middle = |looks: &[Look]| {
        let pieces = held_pieces(&layout, looks);
        let corners: Vec<Vec3> = pieces
            .iter()
            .flat_map(|(triangles, _)| triangles.iter().flatten().copied())
            .collect();
        corners.iter().copied().sum::<Vec3>() / corners.len() as f32
    };
    let left = hand(&layout, Side::Left, Grip::Upright)
        .expect("a left hand")
        .0;
    let alone = middle(&[bow(1)]);
    assert_eq!(alone.x.signum(), left.x.signum());
    let both = middle(&[bow(1), bow(2)]);
    assert!(both.x.abs() < alone.x.abs(), "one each side");
}

/// Every named blunt weapon held by a person is drawn by their hand.
#[test]
fn every_blunt_weapon_held_by_a_person_is_drawn_by_their_hand() {
    use shared::blunt::{Family, commission_blunt, weapon_names};
    use shared::item::Quality;
    use shared::item_form::Limits;
    let layout = Layout::of(CreatureKind::Human).expect("a person has a layout");
    let right = hand(&layout, Side::Right, Grip::Closed)
        .expect("a right hand")
        .0;
    for name in Family::ALL.into_iter().flat_map(weapon_names) {
        let mut rng = Seed::new(1).derive(name).rng();
        let limits = Limits::default();
        let Some(rolled) = commission_blunt(&mut rng, name, Quality::Common, Size::Medium, &limits)
        else {
            continue;
        };
        let form = rolled.form;
        let look = Look::Blunt {
            blunt: crate::item_art::BluntLook::new(&form, (1, 1)),
            quality: None,
        };
        let pieces = held_pieces(&layout, &[look]);
        let corners: Vec<Vec3> = pieces
            .iter()
            .flat_map(|(triangles, _)| triangles.iter().flatten().copied())
            .collect();
        assert!(!corners.is_empty(), "{name}");
        let reach = f32::from(form.head) + f32::from(form.handle) + 400.0;
        for corner in corners {
            assert!(
                corner.is_finite() && corner.distance(right) < reach,
                "{name}: {corner}"
            );
        }
    }
}
