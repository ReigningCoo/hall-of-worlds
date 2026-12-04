use shared::glass::GlassColour;
use shared::item::ItemKind;
use shared::material::Material;
use shared::pottery::Glazing;
use shared::ware::Finish;

use super::*;

/// Every ware kind (`ItemKind::usual_material`).
const WARES: [ItemKind; 7] = [
    ItemKind::Retort,
    ItemKind::Alembic,
    ItemKind::Pelican,
    ItemKind::Cupel,
    ItemKind::SmithsCrucible,
    ItemKind::MortarAndPestle,
    ItemKind::Bowl,
];

#[test]
fn every_ware_is_drawn_as_its_tool_in_any_skin() {
    let skins = [
        Skin {
            material: Material::Glass,
            finish: Some(Finish::Glass(GlassColour::Ruby)),
        },
        Skin {
            material: Material::Stoneware,
            finish: Some(Finish::Glaze(Glazing::Celadon)),
        },
        Skin {
            material: Material::Copper,
            finish: None,
        },
    ];
    for kind in WARES {
        assert!(kind.usual_material().is_some(), "{kind:?} is a ware");
        let mut meshes = Assets::<Mesh>::default();
        let mut materials = Assets::<StandardMaterial>::default();
        let plain = super::super::tool_parts(kind, &mut meshes, &mut materials).len();
        for skin in skins {
            let parts = ware_parts(kind, skin, &mut meshes, &mut materials);
            assert_eq!(parts.len(), plain, "{kind:?} in {skin:?}: the same shape");
        }
    }
}
