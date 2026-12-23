use bevy::prelude::*;
use shared::clothing::{ClothingPiece, roll};
use shared::creature::CreatureKind;
use shared::item::Quality;
use shared::rng::Seed;

use super::*;
use crate::item_art::clothing::ClothingLook;
use crate::item_art::face_shape::{COLUMNS, FaceShape, ROWS};

/// Every so many rolled headcloths and things for the neck, with whether each is over
/// the mouth.
fn cloths() -> impl Iterator<Item = (bool, Look)> {
    [ClothingPiece::Headcloth, ClothingPiece::Neckwear]
        .into_iter()
        .flat_map(|piece| {
            (0..80).map(move |seed| roll(&mut Seed::new(seed).rng(), piece, Quality::Rare))
        })
        .map(|form| {
            let over = covers_mouth(&form.garment);
            let clothing = ClothingLook::new(form, (2, 2));
            let look = Look::Clothing {
                clothing,
                quality: None,
            };
            (over, look)
        })
}

#[test]
fn only_what_goes_over_the_mouth_covers_the_face() {
    let mut seen = [false; 2];
    for (over, look) in cloths() {
        let face = Ends::of(&[look]).face;
        assert_eq!(face == FaceCover::Cloth, over);
        seen[usize::from(over)] = true;
    }
    assert_eq!(seen, [true; 2]);
}

#[test]
fn a_nose_is_pressed_behind_cloth_and_the_brow_is_not() {
    let layout = Layout::of(CreatureKind::Goblin).unwrap();
    let furthest = |cover: FaceCover, above: bool| {
        let shape = FaceShape::new(&layout, Vec3::ZERO, Vec3::ONE).behind(cover);
        (0..ROWS)
            .flat_map(|row| (0..COLUMNS).map(move |column| (row, column)))
            .map(|(row, column)| shape.corner(row, column))
            .filter(|corner| (corner.y > 0.1) == above)
            .map(|corner| corner.z)
            .fold(0.0, f32::max)
    };
    let (bare, cloth) = (FaceCover::None, FaceCover::Cloth);
    assert!(furthest(cloth, false) < furthest(bare, false) - 0.05);
    assert_eq!(furthest(cloth, true), furthest(bare, true));
    assert!(furthest(FaceCover::Helmet, true) <= furthest(bare, true));
}
