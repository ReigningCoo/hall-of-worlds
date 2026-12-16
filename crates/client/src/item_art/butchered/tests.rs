use bevy::mesh::VertexAttributeValues;
use shared::herb::Rgb;
use shared::livestock::{Carcass, Class, Hunted, Livestock};

use super::*;
use crate::item_art::{CAMERA_AT, CAMERA_UP};

const CUTS: [Cut; 17] = [
    Cut::Leg,
    Cut::Rack,
    Cut::Shoulder,
    Cut::Neck,
    Cut::Shank,
    Cut::Belly,
    Cut::Joint,
    Cut::Steak,
    Cut::Trotters,
    Cut::Scraps,
    Cut::Breast,
    Cut::BirdLeg,
    Cut::Wing,
    Cut::Bird,
    Cut::Fillet,
    Cut::Tail,
    Cut::Slab,
];

const COATS: [Coat; 4] = [Coat::Hair, Coat::Fur, Coat::Fleece, Coat::Scales];

/// Every look to check, in every size its item can be.
fn looks() -> Vec<ButcheredLook> {
    let look = |drawing, cells| ButcheredLook {
        drawing,
        tint: Rgb(150, 40, 40),
        coat: Rgb(120, 80, 50),
        cells,
    };
    let cuts = CUTS.into_iter().flat_map(|cut| {
        [(1, 1), (2, 1), (2, 2), (3, 2)].map(|cells| look(Drawing::Cut(cut), cells))
    });
    let hides = COATS
        .into_iter()
        .flat_map(|coat| [(2, 2), (3, 3)].map(|cells| look(Drawing::Hide(coat), cells)));
    cuts.chain(hides).collect()
}

/// How far past its picture a look's model reaches, across and down, leaving
/// room for its edge: at most 0 each way when it fits.
fn overreach(look: ButcheredLook) -> (f32, f32) {
    let mut meshes = Assets::<Mesh>::default();
    let mut materials = Assets::<StandardMaterial>::default();
    let parts = butchered_parts(look, &mut meshes, &mut materials);
    assert!(!parts.is_empty(), "{look:?}");
    let view = Transform::from_translation(CAMERA_AT).looking_at(Vec3::ZERO, CAMERA_UP);
    let (wide, long) = (f32::from(look.cells.0), f32::from(look.cells.1));
    let per_cell = VIEW_WIDTH / wide.max(long);
    let edge = OUTLINE_PIXELS / 64.0 * per_cell;
    let (mut across, mut down) = (f32::MIN, f32::MIN);
    for part in &parts {
        let mesh = meshes.get(&part.mesh).expect("its mesh");
        let Some(VertexAttributeValues::Float32x3(points)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("{look:?}: a mesh without positions");
        };
        for &point in points {
            let at = part.transform.transform_point(Vec3::from(point));
            across = across.max(at.dot(*view.right()).abs() + edge - wide * per_cell / 2.0);
            down = down.max(at.dot(*view.up()).abs() + edge - long * per_cell / 2.0);
        }
    }
    (across, down)
}

#[test]
fn every_cut_and_hide_stays_inside_its_picture() {
    let outside: Vec<String> = looks()
        .into_iter()
        .map(|look| (look, overreach(look)))
        .filter(|(_, (across, down))| *across > 0.001 || *down > 0.001)
        .map(|(look, (across, down))| {
            format!(
                "{:?} {:?}: {across:.3} across, {down:.3} down",
                look.drawing, look.cells
            )
        })
        .collect();
    assert!(outside.is_empty(), "past their pictures: {outside:?}");
}

#[test]
fn every_cut_and_hide_fills_most_of_its_picture() {
    let small: Vec<String> = looks()
        .into_iter()
        .map(|look| (look, overreach(look)))
        .filter(|(look, (across, down))| {
            let per_cell = VIEW_WIDTH / f32::from(look.cells.0.max(look.cells.1));
            across.max(*down) < -0.4 * per_cell
        })
        .map(|(look, (across, down))| {
            format!(
                "{:?} {:?}: {across:.3} across, {down:.3} down",
                look.drawing, look.cells
            )
        })
        .collect();
    assert!(small.is_empty(), "too small: {small:?}");
}

#[test]
fn every_cut_name_has_its_own_shape() {
    let kept = Livestock::built_in().iter().map(Carcass::of_def);
    let hunted = Hunted::built_in().iter().map(Carcass::of_hunted);
    let mut plain = Vec::new();
    for carcass in kept.chain(hunted) {
        for quality in carcass.meat.cuts.qualities() {
            for name in carcass.meat.cuts.get(quality) {
                if Cut::of_name(name, carcass.class) == Cut::Slab {
                    plain.push(format!("{}: {name}", carcass.key));
                }
            }
        }
    }
    assert!(plain.is_empty(), "drawn as the plain slab: {plain:?}");
}

#[test]
fn cut_names_pick_their_shapes() {
    let cases = [
        ("Leg of Mutton", Class::Mammal, Cut::Leg),
        ("Hare Foreleg", Class::Mammal, Cut::Shank),
        ("Ham Hock", Class::Mammal, Cut::Shank),
        ("Ribeye", Class::Mammal, Cut::Steak),
        ("Spare Ribs", Class::Mammal, Cut::Rack),
        ("Pork Belly", Class::Mammal, Cut::Belly),
        ("Bison Hump", Class::Mammal, Cut::Joint),
        ("Boar Trotters", Class::Mammal, Cut::Trotters),
        ("Beef Trimmings", Class::Mammal, Cut::Scraps),
        ("Chicken Breast", Class::Bird, Cut::Breast),
        ("Turkey Drumstick", Class::Bird, Cut::BirdLeg),
        ("Duck Wing", Class::Bird, Cut::Wing),
        ("Goose Carcass", Class::Bird, Cut::Bird),
        ("Shark Steak", Class::Fish, Cut::Fillet),
        ("Eel Tail", Class::Fish, Cut::Tail),
        ("Crocodile Tail", Class::Reptile, Cut::Tail),
        ("Bee Brood", Class::Insect, Cut::Scraps),
        ("Beef", Class::Mammal, Cut::Slab),
    ];
    for (name, class, cut) in cases {
        assert_eq!(Cut::of_name(name, class), cut, "{name}");
    }
}
