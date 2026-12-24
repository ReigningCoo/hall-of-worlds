use shared::creature::CreatureKind;

use super::*;

/// Asked about peoples in turn, so each has just been remembered over another.
#[test]
fn a_remembered_trunk_is_the_frames_own() {
    let frames: Vec<Frame> = CreatureKind::ALL
        .into_iter()
        .filter_map(Frame::of)
        .collect();
    for y in (0..2000).step_by(50).map(|y| y as f32) {
        for frame in &frames {
            let fresh = girth_at(&trunk_levels(frame), y);
            assert_eq!(trunk_half(frame, y), fresh);
            assert_eq!(trunk_half(frame, y), fresh, "asked again");
        }
    }
}
