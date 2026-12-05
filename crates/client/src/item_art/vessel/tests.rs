use shared::vessel::VesselKind;

use super::*;

#[test]
fn every_vessel_has_parts_and_fills_its_cells() {
    let mut meshes = Assets::<Mesh>::default();
    let mut materials = Assets::<StandardMaterial>::default();
    for vessel in VesselKind::ALL {
        let parts = vessel_parts(vessel, None, &mut meshes, &mut materials);
        assert!(parts.len() >= 3, "{vessel:?}");
        let shape = vessel.shape();
        assert_eq!(cells(vessel), (shape.width, shape.height));
    }
}

#[test]
fn a_skin_draws_the_body_in_it() {
    use shared::glass::GlassColour;
    use shared::material::Material;
    use shared::ware::Finish;
    let mut meshes = Assets::<Mesh>::default();
    let mut materials = Assets::<StandardMaterial>::default();
    let blue = Skin {
        material: Material::Glass,
        finish: Some(Finish::Glass(GlassColour::Blue)),
    };
    let parts = vessel_parts(VesselKind::Cup, Some(blue), &mut meshes, &mut materials);
    let see_through = parts.iter().filter(|part| {
        let look = materials.get(&part.material).unwrap();
        look.alpha_mode == AlphaMode::Blend
    });
    assert!(see_through.count() >= 2, "a blue glass cup's body is glass");
}
