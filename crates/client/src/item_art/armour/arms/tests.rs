use super::*;
use shared::armour::Style;
use shared::armour::arms::roll;
use shared::rng::Seed;

fn looks() -> impl Iterator<Item = ArmsLook> {
    let rolled = (0..200u64).map(|seed| roll(&mut Seed::new(seed).rng(), None, Quality::Rare));
    let styled = Style::ALL.into_iter().flat_map(|style| {
        (0..12u64).map(move |seed| roll(&mut Seed::new(seed).rng(), Some(style), Quality::Rare))
    });
    rolled.chain(styled).map(|form| {
        let shape = form.shape();
        ArmsLook::new(form, (shape.width, shape.height))
    })
}

#[test]
fn every_piece_stays_inside_its_picture_with_room_for_its_edge() {
    for look in looks() {
        let (wide, long) = (look.cells.0 as f32, look.cells.1 as f32);
        let per_cell = VIEW_WIDTH / wide.max(long);
        let edge = OUTLINE_PIXELS / PIXELS_PER_CELL * per_cell;
        let model = fitted(&look);
        assert!(!model.parts.is_empty(), "{look:?}");
        for corner in model.parts.iter().flat_map(|(_, t)| t.iter().flatten()) {
            assert!(corner.is_finite(), "{look:?}");
            assert!(
                corner.x.abs() + edge <= wide * per_cell / 2.0 + 0.001,
                "{look:?}"
            );
            assert!(
                corner.y.abs() + edge <= long * per_cell / 2.0 + 0.001,
                "{look:?}"
            );
        }
    }
}

#[test]
fn worn_pieces_are_on_the_arm_off_its_skin_and_above_the_wrist() {
    let frame = Frame::of(CreatureKind::Human).unwrap();
    for look in looks() {
        for &side in look.form.sides.sides() {
            let arm = Arm {
                frame: &frame,
                side,
                bend: 0.0,
            };
            // Points down the arm's middle every 5 mm, worked out once for every corner
            // (working them out for each corner made this test take minutes).
            let middle: Vec<(f32, Vec3)> = (0..=200)
                .map(|step| step as f32 * 5.0)
                .map(|down| (down, arm.centre(down)))
                .collect();
            let model = build_arm(&look.form, &frame, side);
            for corner in model.parts.iter().flat_map(|(_, t)| t.iter().flatten()) {
                // Down the arm, as `Arm` measures it, to the nearest point of its middle.
                let (down, away) = middle
                    .iter()
                    .map(|&(down, centre)| (down, (*corner - centre).length()))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .unwrap();
                assert!(down < arm.elbow() + 255.0, "{look:?} {down}");
                // Over the round of the shoulder, off the skin's.
                let thick = frame.upper_arm as f32;
                if down < thick * 0.42 {
                    let away = (*corner - arm.centre(thick * 0.42)).length();
                    assert!(away > thick * 1.02 + 1.0, "{look:?} {down} {away}");
                    continue;
                }
                assert!(away > arm.skin(down) + 1.0, "{look:?} {down} {away}");
            }
        }
    }
}

#[test]
fn a_whole_sleeve_is_closed_over_the_shoulder() {
    let frame = Frame::of(CreatureKind::Human).unwrap();
    for side in Side::BOTH {
        let arm = Arm {
            frame: &frame,
            side,
            bend: 0.0,
        };
        let mut sleeve = Vec::new();
        capped_sleeve(&mut sleeve, &arm, 200.0, &|_| 8.0, (24, 2.0));
        // Whichever way up from the shoulder's middle, cloth is there.
        let middle = arm.centre(20.0);
        for turn in 0..12 {
            for up in [0.2_f32, 0.6, 1.0, 1.4] {
                let angle = turn as f32 / 12.0 * std::f32::consts::TAU;
                let way = Vec3::new(up.cos() * angle.cos(), up.sin(), up.cos() * angle.sin());
                assert!(
                    sleeve.iter().any(|t| meets(t, middle, way)),
                    "{side:?} {way}"
                );
            }
        }
    }
}

/// Whether a way from a point goes through a triangle.
fn meets([a, b, c]: &[Vec3; 3], from: Vec3, way: Vec3) -> bool {
    let sides = [(a, b), (b, c), (c, a)].map(|(a, b)| (*a - from).cross(*b - from).dot(way));
    let ahead = (*a + *b + *c - from * 3.0).dot(way) > 0.0;
    ahead && (sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0))
}
