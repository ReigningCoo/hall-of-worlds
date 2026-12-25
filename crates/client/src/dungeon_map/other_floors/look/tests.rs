use super::super::super::sight_lines::{MaskSide, SightMask};
use super::*;

/// One of the scene's materials, cut by the edge of sight.
fn scene_material(side: MaskSide, sepia: bool) -> SurfaceMaterial {
    let mut extension = SightMask::new(Handle::default(), side);
    extension.set_sepia(sepia);
    SurfaceMaterial {
        base: StandardMaterial::default(),
        extension,
    }
}

/// A copy just made has the lit surface's look: with nothing else to change,
/// it still becomes the remembered one's, uncut.
#[test]
fn a_new_copy_takes_the_remembered_look() {
    let mut materials = Assets::<SurfaceMaterial>::default();
    let scene = materials.add(scene_material(MaskSide::OutOfSight, true));
    let copy = materials.add(scene_material(MaskSide::InSight, false));
    let alike = |materials: &Assets<SurfaceMaterial>| {
        let of = |handle| &materials.get(handle).unwrap().extension;
        of(&copy).uncut_like(of(&scene))
    };
    assert!(!alike(&materials));
    follow(&mut materials, (&scene, &copy), 1.0, None);
    assert!(alike(&materials));
}

/// Floor Textures going off reaches the other floors too.
#[test]
fn a_copy_follows_plain_pictures() {
    let mut materials = Assets::<SurfaceMaterial>::default();
    let scene = materials.add(scene_material(MaskSide::InSight, false));
    let copy = materials.add(scene_material(MaskSide::InSight, false));
    follow(&mut materials, (&scene, &copy), 1.0, None);
    if let Some(mut material) = materials.get_mut(&scene) {
        material.extension.set_plain(true);
    }
    follow(&mut materials, (&scene, &copy), 1.0, None);
    assert!(materials.get(&copy).unwrap().extension.plain());
}
