//! Belt holders and spanning tools: a quiver, a bolt case and a shot pouch of
//! leather on wood; a belt hook, goat's foot, windlass and cranequin of iron.

use bevy::prelude::*;
use shared::item::ItemKind;

use super::model::{Model, Stuff};

/// The model of one, the leather as main and wood as second.
pub(super) fn gear(kind: ItemKind) -> Model {
    let mut model = Model::default();
    match kind {
        ItemKind::Quiver => quiver(&mut model),
        ItemKind::BoltCase => bolt_case(&mut model),
        ItemKind::ShotPouch => shot_pouch(&mut model),
        ItemKind::BeltHook => belt_hook(&mut model),
        ItemKind::GoatsFoot => goats_foot(&mut model),
        ItemKind::Windlass => windlass(&mut model),
        _ => cranequin(&mut model),
    }
    model
}

/// A tall leather tube on a wooden base, wider at the mouth, with a strap.
fn quiver(model: &mut Model) {
    model.rod(
        Stuff::Main,
        &[
            (Vec2::new(0.0, -300.0), 55.0),
            (Vec2::new(0.0, 280.0), 75.0),
        ],
    );
    model.rod(
        Stuff::Second,
        &[
            (Vec2::new(0.0, -315.0), 58.0),
            (Vec2::new(0.0, -290.0), 58.0),
        ],
    );
    for at in [-150.0, 260.0] {
        model.rod(
            Stuff::Dark,
            &[
                (Vec2::new(0.0, at - 10.0), 76.0),
                (Vec2::new(0.0, at + 10.0), 76.0),
            ],
        );
    }
    model.rod(
        Stuff::Leather,
        &[
            (Vec2::new(-60.0, 240.0), 8.0),
            (Vec2::new(70.0, -160.0), 8.0),
        ],
    );
}

/// A tapering wooden box covered in leather, with a lid strapped down.
fn bolt_case(model: &mut Model) {
    model.slab(
        Stuff::Main,
        &[
            (Vec2::new(0.0, -170.0), 70.0, 40.0),
            (Vec2::new(0.0, 160.0), 100.0, 45.0),
        ],
    );
    model.block(
        Stuff::Second,
        Vec3::new(0.0, 175.0, 0.0),
        Vec3::new(105.0, 18.0, 48.0),
    );
    model.slab(
        Stuff::Dark,
        &[
            (Vec2::new(0.0, 120.0), 102.0, 47.0),
            (Vec2::new(0.0, 135.0), 102.0, 47.0),
        ],
    );
    model.ball(
        Stuff::Metal,
        Vec3::new(0.0, 128.0, 48.0),
        Vec3::new(12.0, 10.0, 4.0),
    );
}

/// A rounded leather pouch on its side, its neck gathered and tied.
fn shot_pouch(model: &mut Model) {
    model.ball(
        Stuff::Main,
        Vec3::new(30.0, 0.0, 0.0),
        Vec3::new(110.0, 70.0, 45.0),
    );
    model.rod(
        Stuff::Main,
        &[
            (Vec2::new(-90.0, 0.0), 30.0),
            (Vec2::new(-140.0, 0.0), 22.0),
        ],
    );
    model.rod(
        Stuff::String,
        &[
            (Vec2::new(-100.0, 0.0), 32.0),
            (Vec2::new(-112.0, 0.0), 32.0),
        ],
    );
    model.plate(
        Stuff::Main,
        &[
            Vec2::new(-140.0, -20.0),
            Vec2::new(-185.0, -45.0),
            Vec2::new(-185.0, 45.0),
            Vec2::new(-140.0, 20.0),
        ],
        6.0,
    );
}

/// A piece of belt with an iron hook, doubled, hanging from it.
fn belt_hook(model: &mut Model) {
    model.block(
        Stuff::Leather,
        Vec3::new(0.0, 60.0, 0.0),
        Vec3::new(90.0, 25.0, 6.0),
    );
    model.block(
        Stuff::Metal,
        Vec3::new(0.0, 60.0, 8.0),
        Vec3::new(30.0, 30.0, 4.0),
    );
    for side in [-1.0, 1.0] {
        model.rod(
            Stuff::Metal,
            &[
                (Vec2::new(side * 14.0, 40.0), 6.0),
                (Vec2::new(side * 14.0, -50.0), 6.0),
                (Vec2::new(side * 30.0, -80.0), 6.0),
                (Vec2::new(side * 45.0, -55.0), 5.0),
            ],
        );
    }
}

/// A lever: a long handle with a fork at the top, each arm ending in a hook.
fn goats_foot(model: &mut Model) {
    model.rod(
        Stuff::Metal,
        &[
            (Vec2::new(0.0, -300.0), 11.0),
            (Vec2::new(0.0, 120.0), 13.0),
        ],
    );
    model.rod(
        Stuff::Leather,
        &[
            (Vec2::new(0.0, -300.0), 15.0),
            (Vec2::new(0.0, -200.0), 15.0),
        ],
    );
    for side in [-1.0, 1.0] {
        model.rod(
            Stuff::Metal,
            &[
                (Vec2::new(0.0, 110.0), 9.0),
                (Vec2::new(side * 50.0, 200.0), 8.0),
                (Vec2::new(side * 55.0, 290.0), 8.0),
                (Vec2::new(side * 35.0, 300.0), 6.0),
            ],
        );
    }
    model.bar(
        Stuff::Metal,
        Vec3::new(-60.0, 150.0, 0.0),
        Vec3::new(60.0, 150.0, 0.0),
        6.0,
    );
}

/// A frame with two pulley wheels at its far end, a cranked axle at its near
/// end, and the cords between.
fn windlass(model: &mut Model) {
    for side in [-1.0, 1.0] {
        model.block(
            Stuff::Metal,
            Vec3::new(side * 70.0, 0.0, 0.0),
            Vec3::new(8.0, 150.0, 12.0),
        );
        model.hoop(
            Stuff::Metal,
            Vec3::new(side * 40.0, 140.0, 0.0),
            26.0,
            6.0,
            8.0,
        );
        model.rod(
            Stuff::String,
            &[
                (Vec2::new(side * 40.0, 115.0), 3.0),
                (Vec2::new(side * 30.0, -110.0), 3.0),
            ],
        );
        // A crank each side of the axle.
        model.bar(
            Stuff::Metal,
            Vec3::new(side * 78.0, -130.0, 0.0),
            Vec3::new(side * 120.0, -130.0, 0.0),
            7.0,
        );
        model.bar(
            Stuff::Metal,
            Vec3::new(side * 120.0, -130.0, 0.0),
            Vec3::new(side * 120.0, -190.0, 0.0),
            7.0,
        );
        model.rod(
            Stuff::Second,
            &[
                (Vec2::new(side * 120.0, -190.0), 12.0),
                (Vec2::new(side * 120.0, -230.0), 12.0),
            ],
        );
    }
    model.bar(
        Stuff::Second,
        Vec3::new(-70.0, -130.0, 0.0),
        Vec3::new(70.0, -130.0, 0.0),
        18.0,
    );
}

/// A round gear housing with a crank, a toothed rack through it ending in
/// claws for the string, and a cord loop to hold it to the stock.
fn cranequin(model: &mut Model) {
    model.hoop(Stuff::Metal, Vec3::new(0.0, -60.0, 0.0), 45.0, 22.0, 24.0);
    model.block(
        Stuff::Metal,
        Vec3::new(0.0, -60.0, 0.0),
        Vec3::new(30.0, 30.0, 22.0),
    );
    model.block(
        Stuff::Metal,
        Vec3::new(0.0, 60.0, 0.0),
        Vec3::new(14.0, 170.0, 8.0),
    );
    for at in 0..9 {
        let y = -80.0 + at as f32 * 30.0;
        model.block(
            Stuff::Dark,
            Vec3::new(16.0, y, 0.0),
            Vec3::new(5.0, 7.0, 7.0),
        );
    }
    for side in [-1.0, 1.0] {
        model.rod(
            Stuff::Metal,
            &[
                (Vec2::new(0.0, 225.0), 7.0),
                (Vec2::new(side * 35.0, 230.0), 7.0),
                (Vec2::new(side * 35.0, 200.0), 6.0),
            ],
        );
    }
    model.bar(
        Stuff::Metal,
        Vec3::new(45.0, -60.0, 0.0),
        Vec3::new(150.0, -60.0, 0.0),
        7.0,
    );
    model.bar(
        Stuff::Metal,
        Vec3::new(150.0, -60.0, 0.0),
        Vec3::new(150.0, -150.0, 0.0),
        7.0,
    );
    model.rod(
        Stuff::Second,
        &[
            (Vec2::new(150.0, -150.0), 13.0),
            (Vec2::new(150.0, -200.0), 13.0),
        ],
    );
    model.hoop(Stuff::String, Vec3::new(-20.0, -170.0, 0.0), 45.0, 5.0, 5.0);
}
