use shared::body::Layout;

use super::wearer::Covered;
use super::*;

fn corners(model: &Model) -> impl Iterator<Item = Vec3> + '_ {
    (model.parts.iter()).flat_map(|(_, triangles)| triangles.iter().flatten().copied())
}

fn lowest(model: &Model) -> f32 {
    corners(model)
        .map(|corner| corner.y)
        .fold(f32::MAX, f32::min)
}

/// On everyone who can wear one, over clothes or armour: down to the calf, or
/// a taur's hips, and never on the ground.
#[test]
fn a_cloak_hangs_on_every_people() {
    for kind in CreatureKind::ALL {
        let Some(layout) = Layout::of(kind) else {
            continue;
        };
        let Some((frame, _)) = layout.worn_frame() else {
            continue;
        };
        for torso in [false, true] {
            let mut wearer = Wearer::of(&layout, &[]);
            wearer.covered = Covered {
                torso,
                ..Covered::default()
            };
            let model = build(&ClothingForm::CLOAK, &frame, Fit::Worn(wearer));
            assert!(corners(&model).count() > 0, "{kind:?}");
            assert!(corners(&model).all(|c| c.is_finite()), "{kind:?}");
            assert!(lowest(&model) > 0.0, "{kind:?}");
            if wearer.taur {
                assert!(
                    lowest(&model) > (frame.hip - frame.thigh) as f32,
                    "{kind:?}"
                );
            }
        }
    }
}

/// It hangs behind the body below the shoulders, so nobody's front is hidden.
#[test]
fn a_cloak_hangs_behind() {
    let frame = Frame::of(CreatureKind::Human).unwrap();
    let model = build(&ClothingForm::CLOAK, &frame, Fit::Worn(Wearer::default()));
    assert!(lowest(&model) < frame.knee as f32);
    let waist = frame.waist as f32;
    for corner in corners(&model).filter(|corner| corner.y < waist) {
        assert!(corner.z < 0.0, "{corner}");
    }
}

#[test]
fn its_picture_fits_its_cells() {
    let look = ClothingLook::new(ClothingForm::CLOAK, (2, 3));
    let (low, high) = fitted(&look).bounds();
    assert!(high.x - low.x <= VIEW_WIDTH * 2.0 / 3.0);
    assert!(high.y - low.y <= VIEW_WIDTH);
}
