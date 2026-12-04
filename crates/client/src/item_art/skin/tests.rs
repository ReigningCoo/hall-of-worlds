use shared::glass::GlassColour;
use shared::id::Id;
use shared::item::{Item, ItemKind};
use shared::item_form::ItemForm;
use shared::material::Material;
use shared::pottery::Glazing;
use shared::vessel::{VesselForm, VesselKind};
use shared::ware::Finish;

use super::*;

fn cup(form: VesselForm) -> Item {
    let mut item = Item::new(Id::for_test(1), ItemKind::Vessel);
    item.form = Some(ItemForm::Vessel(form));
    item
}

#[test]
fn a_usual_vessel_keeps_its_own_picture() {
    let plain = cup(VesselForm::new(VesselKind::Cup));
    assert_eq!(Skin::of_vessel(&plain), None);
    let mut glazed = cup(VesselForm::new(VesselKind::Cup));
    glazed.set_finish(Finish::Glaze(Glazing::Tin));
    let skin = Skin::of_vessel(&glazed).unwrap();
    assert_eq!(skin.material, Material::Earthenware);
    let stoneware = cup(VesselForm::new(VesselKind::Cup).made_of(Material::Stoneware));
    assert!(Skin::of_vessel(&stoneware).is_some());
}

#[test]
fn every_ware_has_a_skin_of_its_material() {
    let retort = Item::new(Id::for_test(2), ItemKind::Retort);
    let skin = Skin::of_ware(&retort).unwrap();
    assert_eq!((skin.material, skin.finish), (Material::Glass, None));
    let mut blue = retort.clone();
    blue.set_finish(Finish::Glass(GlassColour::Blue));
    assert_eq!(
        Skin::of_ware(&blue).unwrap().finish,
        Some(Finish::Glass(GlassColour::Blue))
    );
    assert_eq!(
        Skin::of_ware(&Item::new(Id::for_test(3), ItemKind::Saw)),
        None
    );
}

#[test]
fn glass_is_see_through_and_glazes_shine() {
    let clear = skin_material(Skin {
        material: Material::Glass,
        finish: Some(Finish::Glass(GlassColour::Clear)),
    });
    assert_eq!(clear.alpha_mode, AlphaMode::Blend);
    let glaze = skin_material(Skin {
        material: Material::Stoneware,
        finish: Some(Finish::Glaze(Glazing::Celadon)),
    });
    let bare = skin_material(Skin {
        material: Material::Stoneware,
        finish: None,
    });
    assert!(glaze.perceptual_roughness < bare.perceptual_roughness);
    assert_ne!(glaze.base_color, bare.base_color);
}
