use super::*;

#[test]
fn a_cloud_stays_thick_until_near_its_end_and_a_glow_dims_from_the_first() {
    let colour = LinearRgba::new(0.5, 0.25, 0.125, 0.5);
    let (glow, mist) = (Fades::Glow(colour), Fades::Mist(colour));
    assert_eq!((glow.at(0.0), mist.at(0.0)), (colour, colour));
    let half = mist.at(0.5);
    assert_eq!(half.red, colour.red);
    assert!(half.alpha > colour.alpha * 0.9);
    assert!(glow.at(0.5).red < colour.red * 0.3);
    assert_eq!((glow.at(1.0).red, mist.at(1.0).alpha), (0.0, 0.0));
}

#[test]
fn pieces_stay_over_their_ground_as_the_origin_moves() {
    let mut app = App::new();
    app.init_resource::<DrawnGround>()
        .add_systems(Update, follow_origin);
    let fx = Fx {
        born: 0.0,
        life: 1.0,
        size: Vec3::ONE,
        grow: Grow::Steady,
        fades: None,
    };
    let piece = app.world_mut().spawn((Transform::default(), fx)).id();
    app.update();
    let mut ground = app.world_mut().resource_mut::<DrawnGround>();
    ground.origin.x += 3;
    ground.origin.y -= 2;
    app.update();
    app.update();
    let at = app.world().get::<Transform>(piece).unwrap().translation;
    assert_eq!(at, Vec3::new(-3.0, 0.0, 2.0) * CELL_SIZE);
}
