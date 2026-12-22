use super::super::VIEW_WIDTH;
use super::super::body::morph_placed;
use super::*;

/// Every kind with a body drawn.
fn kinds() -> Vec<CreatureKind> {
    CreatureKind::ALL
        .into_iter()
        .filter(|&kind| Layout::of(kind).is_some())
        .collect()
}

/// Whether a kind is a four-legged animal, whose smooth skin takes longer to make.
fn is_animal(kind: CreatureKind) -> bool {
    use shared::body::Role;
    let layout = Layout::of(kind).expect("drawn");
    layout.limbs().any(|limb| limb.role == Role::Foreleg)
}

/// Every pair of bodies: at every step, or for a pair with an animal at one of them,
/// a different one from pair to pair, so every animal is still seen at them all.
#[test]
fn every_step_between_any_two_bodies_stays_in_its_picture() {
    let kinds = kinds();
    let threads = std::thread::available_parallelism().map_or(4, |count| count.get());
    std::thread::scope(|scope| {
        for thread in 0..threads {
            let kinds = &kinds;
            scope.spawn(move || {
                for (row, &from) in kinds.iter().enumerate().skip(thread).step_by(threads) {
                    for (column, &to) in kinds.iter().enumerate() {
                        let only = 1 + ((row + column) % (MORPH_STEPS as usize - 1)) as u8;
                        let animal = is_animal(from) || is_animal(to);
                        for step in (1..MORPH_STEPS).filter(|step| !animal || *step == only) {
                            stays_in_its_picture(from, to, step);
                        }
                    }
                }
            });
        }
    });
}

fn stays_in_its_picture(from: CreatureKind, to: CreatureKind, step: u8) {
    let plain = Appearance::default();
    let Some(Look::Morph(look)) = morph_look((from, &plain), (to, &plain), step) else {
        panic!("{from:?} into {to:?}");
    };
    let placed = morph_placed(&look);
    assert!(!placed.is_empty(), "{from:?} into {to:?} at {step}");
    for corner in placed.iter().flat_map(|(shaped, _)| shaped.corners()) {
        assert!(corner.is_finite(), "{from:?} into {to:?} at {step}");
        // Square, two cells: half the view each way, less the edge's room.
        let reach = corner.x.abs().max(corner.y.abs());
        assert!(reach <= VIEW_WIDTH / 2.0, "{from:?} into {to:?} at {step}");
    }
}

#[test]
fn steps_run_from_one_body_to_the_other() {
    let plain = Appearance::default();
    let along = |step| match morph_look(
        (CreatureKind::Human, &plain),
        (CreatureKind::Horse, &plain),
        step,
    ) {
        Some(Look::Morph(look)) => look.along(),
        _ => panic!("a person and a horse have bodies"),
    };
    assert_eq!(along(0), 0);
    assert_eq!(along(MORPH_STEPS), BLEND_WHOLE);
    assert!((1..MORPH_STEPS).all(|step| along(step) > along(step - 1)));
}

#[test]
fn colours_blend_from_one_to_the_other() {
    let a = Colours::PLAIN;
    let b = Colours {
        skin: [0, 0, 0],
        ..Colours::PLAIN
    };
    assert_eq!(blend_colours(&a, &b, 0), a);
    assert_eq!(blend_colours(&a, &b, BLEND_WHOLE), b);
    // 199 halfway to 0.
    assert_eq!(blend_colours(&a, &b, BLEND_WHOLE / 2).skin[0], 100);
}
