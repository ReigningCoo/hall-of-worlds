use super::*;
use crate::item::{Item, ItemKind};
use crate::item_form::ItemForm;
use crate::material::Material;

#[test]
fn every_usual_material_is_one_a_ware_takes() {
    for kind in ItemKind::ALL {
        if let Some(material) = kind.usual_material() {
            assert!(kind.ware_takes(material), "{kind:?}");
        }
    }
}

#[test]
fn only_another_material_keeps_a_form() {
    assert_eq!(ware_to(ItemKind::Retort, Some(Material::Glass)), Ok(None));
    assert_eq!(ware_to(ItemKind::Retort, None), Ok(None));
    let copper = ware_to(ItemKind::Alembic, Some(Material::Copper));
    assert_eq!(
        copper,
        Ok(Some(WareForm {
            material: Material::Copper
        }))
    );
    assert!(ware_to(ItemKind::Pelican, Some(Material::Oak)).is_err());
}

#[test]
fn an_old_ware_is_its_usual_material() {
    let mut bowl = Item::new(crate::id::Id::for_test(1), ItemKind::Bowl);
    assert_eq!(bowl.made_of(), Some(Material::Wood));
    bowl.form = Some(ItemForm::Ware(WareForm {
        material: Material::Stoneware,
    }));
    assert_eq!(bowl.made_of(), Some(Material::Stoneware));
    assert_eq!(bowl.name(), "Stoneware Bowl");
}
