//! The livestock's parts (livestock plan PR 2): each drawn where it belongs, in the
//! right group, standing clear of the ground and inside its picture.

use super::*;
use shared::body::{Coat, Ears, Feet, Horns, Tail};
use shared::creature::CreatureKind;

fn cattle() -> Layout {
    Layout::of(CreatureKind::Cattle).unwrap()
}

fn hen() -> Layout {
    Layout::of(CreatureKind::Chicken).unwrap()
}

/// More triangles in `group` of the body's pieces with the change than without.
fn adds(before: Layout, change: impl Fn(&mut Layout), group: usize) -> Layout {
    let mut after = before;
    change(&mut after);
    let count = |layout: &Layout| {
        morph::pieces(layout, Hair::NONE, &Colours::PLAIN)[group]
            .triangles
            .len()
    };
    assert!(
        count(&after) > count(&before),
        "group {group}: {:?}",
        after.parts
    );
    fits(&after);
    after
}

/// Inside its picture, every point finite.
fn fits(layout: &Layout) {
    let (wide, long) = cells(layout);
    let per_cell = VIEW_WIDTH / (wide.max(long) as f32);
    for corner in fit::fitted(layout, 1750, Hair::NONE, &Colours::PLAIN)
        .iter()
        .flat_map(Shaped::corners)
    {
        assert!(corner.is_finite());
        assert!(corner.x.abs() <= wide as f32 * per_cell / 2.0);
        assert!(corner.y.abs() <= long as f32 * per_cell / 2.0);
    }
}

const FEATHERS: usize = 3;
const DETAILS: usize = 7;
const MANE: usize = 5;
const FLESH: usize = 6;

#[test]
fn antlers_rise_above_the_head_with_their_tines() {
    let plain = adds(cattle(), |l| l.parts.antlers = 700, DETAILS);
    let tined = adds(plain, |l| l.parts.tines = 4, DETAILS);
    let top = |layout: &Layout| {
        let skin = build(layout);
        let details = details(layout, &Colours::PLAIN, &skin.triangles, &Ends::default());
        (skin.corners().chain(details.corners()))
            .map(|corner| corner.y)
            .fold(f32::MIN, f32::max)
    };
    let mut bare = cattle();
    bare.parts.horns = Horns::None;
    // Well above the withers, which are higher than a cow's lowered head.
    assert!(top(&tined) > top(&bare) + 300.0);
}

#[test]
fn a_ram_has_coiled_horns_beside_its_face() {
    let mut ram = cattle();
    ram.parts.horns = Horns::Spiral;
    ram.parts.horn_length = 700;
    let paths = horns_of(&ram);
    assert_eq!(paths.len(), 2);
    // Coiled: its tip comes back near its root, below it.
    let path = &paths[0];
    let (root, tip) = (path[0].0, path[path.len() - 1].0);
    let length: f32 = path.windows(2).map(|p| (p[1].0 - p[0].0).length()).sum();
    assert!((tip - root).length() < length * 0.5);
    assert!(tip.y < root.y);
    fits(&ram);
}

#[test]
fn humps_fleece_and_long_ears_are_skin() {
    // All one skin of about as many triangles whatever it takes in, so by how far it
    // reaches: up, and out to the sides.
    let reach = |layout: &Layout, way: Vec3| {
        fits(layout);
        (skin::build(layout).corners())
            .map(|corner| corner.dot(way))
            .fold(f32::MIN, f32::max)
    };
    let plain = cattle();
    for humps in [1, 2] {
        let mut humped = cattle();
        (humped.parts.humps, humped.parts.hump) = (humps, 250);
        let rise = reach(&humped, Vec3::Y) - reach(&plain, Vec3::Y);
        assert!(rise > 100.0, "{humps}: {rise}");
    }
    let mut woolly = cattle();
    (woolly.parts.coat_shape, woolly.parts.coat_length) = (Coat::Fleece, 60);
    assert!(reach(&woolly, Vec3::X) > reach(&plain, Vec3::X) + 30.0);
    let mut long = cattle();
    long.parts.ear_shape = Ears::Long;
    long.parts.ears = 300;
    fits(&long);
}

#[test]
fn a_beard_and_a_skirt_are_long_hair_off_the_ground() {
    adds(cattle(), |l| l.parts.beard = 150, MANE);
    let yak = adds(
        cattle(),
        |l| (l.parts.coat_shape, l.parts.coat_length) = (Coat::Skirt, 2000),
        MANE,
    );
    assert!(coat_hair(&yak).corners().all(|corner| corner.y > 0.0));
}

#[test]
fn combs_wattles_snoods_and_caruncles_are_bare_red_skin() {
    // A hen's comb and wattles are no longer in her feathers' colour.
    assert!(!flesh(&hen()).is_empty());
    let mut bare = hen();
    (bare.parts.comb, bare.parts.wattles) = (0, 0);
    assert!(flesh(&bare).is_empty());
    adds(bare, |l| l.parts.snood = 60, FLESH);
    adds(bare, |l| l.parts.caruncles = 6, FLESH);
    adds(bare, |l| l.parts.wattles = 40, FLESH);
}

#[test]
fn a_bill_tusks_and_webbed_feet_are_drawn() {
    let mut billed = hen();
    billed.parts.animal = Some(CreatureKind::Duck);
    assert_ne!(
        birds::Kind::of(&billed).swept(),
        birds::Kind::of(&hen()).swept()
    );
    fits(&billed);
    adds(cattle(), |l| l.parts.tusks = 120, DETAILS);
    // Three toes and webs between, in place of four toes.
    let mut webbed = hen();
    webbed.parts.feet = Feet::Webbed;
    let feet = |layout: &Layout| details(layout, &Colours::PLAIN, &[], &Ends::default());
    assert_ne!(feet(&webbed), feet(&hen()));
    assert!(feet(&webbed).corners().all(|corner| corner.y >= -1.0));
    fits(&webbed);
}

#[test]
fn sickles_are_feathers_rising_behind_and_spurs_are_apart() {
    let mut tailless = hen();
    tailless.parts.tail = 0;
    let cock = adds(
        tailless,
        |l| (l.parts.tail_shape, l.parts.tail) = (Tail::Sickle, 250),
        FEATHERS,
    );
    let rump = cock.spine.rings[0];
    let top = birds::feathers(&cock)
        .corners()
        .map(|c| c.y)
        .fold(f32::MIN, f32::max);
    assert!(top > cock.spine.base[1] as f32 + rump.back as f32);
    adds(cock, |l| l.parts.spurs = 20, DETAILS);
}

#[test]
fn a_knob_sits_on_a_bill() {
    let mut goose = Layout::of(CreatureKind::Goose).unwrap();
    goose.parts.knob = 0;
    adds(goose, |l| l.parts.knob = 20, DETAILS);
}

#[test]
fn a_fanned_tail_is_feathers_standing_up_behind() {
    let mut tailless = hen();
    tailless.parts.tail = 0;
    let turkey = adds(
        tailless,
        |l| (l.parts.tail_shape, l.parts.tail) = (Tail::Fan, 200),
        FEATHERS,
    );
    let fan = birds::feathers(&turkey);
    let rump = turkey.spine.rings[0];
    let top = fan.corners().map(|c| c.y).fold(f32::MIN, f32::max);
    assert!(top > turkey.spine.base[1] as f32 + rump.back as f32);
}
