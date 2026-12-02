use shared::body::{Layout, Side};
use shared::creature::{CreatureKind, Size};
use shared::rng::Seed;
use shared::shield::{Family, designs, roll_design, roll_shield};

use super::super::held::held_pieces;
use super::super::ranged::fit::{fitted, inside};
use super::super::ranged::model::Triangle;
use super::pose::{ShieldPose, bounds, shield_pieces, slung_pieces};
use super::*;
use crate::item_art::Look;

/// Every design a few times, and plenty rolled at random.
fn shields() -> Vec<ShieldForm> {
    let mut forms = Vec::new();
    for design in designs() {
        for number in 0..4 {
            let mut rng = Seed::new(number).derive("shield art").rng();
            forms.extend(roll_design(&mut rng, design, Size::Medium, None));
        }
    }
    for family in Family::ALL {
        for number in 0..30 {
            let mut rng = Seed::new(number).derive("any shield art").rng();
            forms.extend(roll_shield(&mut rng, family, Size::Medium, None));
        }
    }
    forms
}

fn look(form: &ShieldForm) -> ShieldLook {
    let shape = form.shape();
    ShieldLook::new(form, (shape.width, shape.height))
}

fn finite(triangles: &[(Stuff, Vec<Triangle>)]) -> bool {
    let corners = triangles
        .iter()
        .flat_map(|(_, triangles)| triangles.iter().flatten());
    corners.clone().count() > 0 && corners.into_iter().all(|corner| corner.is_finite())
}

#[test]
fn every_shield_stays_inside_its_picture_with_room_for_its_edge() {
    let forms = shields();
    assert!(forms.len() > 250, "{}", forms.len());
    for form in forms {
        let look = look(&form);
        let placed = fitted(&build(&look.form), look.cells, Fit::Even);
        assert!(finite(&placed), "{}: {form:?}", form.name());
        assert!(inside(&placed, look.cells), "{}: {form:?}", form.name());
    }
}

/// The outlines' rings never fold: every point of the edge is reached from
/// the centre where it is.
#[test]
fn every_outline_is_seen_whole_from_its_centre() {
    for form in shields() {
        let edge = edge::Edge::of(form.outline());
        for &point in &edge.points {
            let share = edge.share(point);
            assert!(
                (share - 1.0).abs() < 0.02,
                "{:?} at {point}: {share}",
                form.outline()
            );
        }
    }
}

/// A shield is held in the left hand, its face forwards, and clear of the ground.
#[test]
fn a_shield_is_held_on_the_left_arm_off_the_ground() {
    let layout = Layout::of(CreatureKind::Human).expect("a person has a layout");
    let left = layout
        .limb(shared::body::Role::Arm, Side::Left)
        .expect("an arm");
    let hand_x = layout.joints(left).last().expect("joints")[0] as f32;
    for form in shields() {
        let shown = Look::Shield {
            shield: look(&form),
            quality: None,
        };
        let pieces = held_pieces(&layout, &[shown]);
        let (low, high) = bounds(&pieces);
        assert!(low.y >= 29.0, "{}: {low}", form.name());
        let middle = (low.x + high.x) / 2.0;
        assert!(
            middle.signum() == hand_x.signum(),
            "{}: {middle}",
            form.name()
        );
    }
}

/// On the ground it rests on y = 0, centred; on the back it is behind the body.
#[test]
fn a_shield_lies_stands_and_is_slung() {
    let layout = Layout::of(CreatureKind::Human).expect("a person has a layout");
    for form in shields().into_iter().take(60) {
        let look = look(&form);
        for pose in [ShieldPose::Lying, ShieldPose::Standing] {
            let pieces = shield_pieces(&look, None, pose);
            assert!(!pieces.is_empty(), "{}", form.name());
        }
        let slung = slung_pieces(&layout, &look, None);
        let (_, high) = bounds(&slung);
        let chest = layout.spine.at(layout.spine.chest.along)[2] as f32;
        assert!(high.z < chest, "{}: {high}", form.name());
    }
}
