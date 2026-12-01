//! Boomerangs coming back, lines and entangling (ranged weapons plan PR 7).

use super::*;
use crate::bonus::{Source, Stat};
use crate::creature::{Location, Size};
use crate::id::Id;
use crate::item::{Item, Quality};
use crate::item_form::ItemForm;
use crate::rng::Seed;
use crate::spot::Spot;

fn design(design: Design) -> Item {
    let mut rng = Seed::new(3).rng();
    let form = roll_design(&mut rng, design, Size::Medium, None).expect("one");
    let mut item = Item::new(Id::for_test(10), form.family().kind());
    item.form = Some(ItemForm::Ranged(form));
    item
}

/// A blunt weapon made by name (a knobkerrie, an aklys), as a commission.
fn blunt(name: &str) -> Item {
    let mut item = Item::new(Id::for_test(10), crate::item::ItemKind::Club);
    let limits = crate::item_form::Limits::NONE;
    assert!(crate::item_form::give_commission(
        &mut item,
        name,
        Size::Medium,
        &limits
    ));
    item
}

#[test]
fn boomerangs_return_and_lines_reach() {
    assert!(returns(&design(Design::Boomerang)));
    assert!(!returns(&blunt("Knobkerrie")));
    let net = design(Design::ThrowingNet);
    assert_eq!(line_units(&net), Some(NET_LINE_MM / 8));
    let lasso = design(Design::Lasso);
    let Some(ItemForm::Ranged(form)) = &lasso.form else {
        panic!("a lasso");
    };
    assert_eq!(line_units(&lasso), Some(u64::from(form.length) / 8));
    assert_eq!(line_units(&design(Design::Bolas)), None);
    assert_eq!(line_units(&blunt("Aklys")), Some(AKLYS_LINE_MM / 8));
    let rope_dart = blunt("Rope Dart");
    let Some(ItemForm::Blunt(form)) = &rope_dart.form else {
        panic!("a rope dart");
    };
    assert_eq!(line_units(&rope_dart), Some(u64::from(form.handle) / 8));
    assert_eq!(line_units(&blunt("Knobkerrie")), None);
    assert_eq!(Entangler::of(&net), Some(Entangler::Net));
    assert_eq!(Entangler::of(&design(Design::Boomerang)), None);
}

#[test]
fn a_flight_comes_back_where_it_left() {
    let from = Spot::new(1000, 1000);
    let out = Flight::straight(from, Spot::new(5000, 1000), 0, 10_000);
    let back = out.returning();
    assert_eq!(
        (back.from, back.to, back.ending),
        (out.to, from, Ending::Back)
    );
    assert_eq!(back.speed, 7000);
    assert_eq!(back.at(back.length), from);
}

#[test]
fn catching_grows_with_skill_and_agility() {
    assert_eq!(catch_per_mille(0, 100), CATCH_PER_MILLE);
    assert!(catch_per_mille(80, 100) > catch_per_mille(0, 100));
    assert!(catch_per_mille(0, 50) < catch_per_mille(0, 100));
    assert_eq!(catch_per_mille(100, 400), CATCH_LIMITS.1);
}

#[test]
fn bolas_trip_by_the_legs_and_slow_elsewhere() {
    let tripped = bolas(Some(Location::Legs), Size::Medium, 0);
    assert_eq!(tripped[0].source, Source::Entangled(Tangle::Tripped));
    assert!(Tangle::Tripped.holds() && !Tangle::Slowed.holds());
    assert_eq!(tripped[1].source, Source::Entangled(Tangle::Slowed));
    assert!(tripped[1].end > tripped[0].end);
    assert_eq!(tripped[1].bonuses[0].stat, Stat::Speed);
    let slowed = bolas(Some(Location::Torso), Size::Medium, 0);
    assert_eq!(slowed.len(), 1);
    assert_eq!(
        bolas(Some(Location::Legs), Size::Huge, 0).len(),
        1,
        "too big to trip"
    );
}

#[test]
fn holds_last_by_skill_and_strength() {
    let q = Quality::Common;
    let plain = hold_ms(Entangler::Net, q, 0, 100, false);
    assert_eq!(plain, NET_MS);
    assert!(hold_ms(Entangler::Net, q, 100, 100, false) > plain);
    assert!(hold_ms(Entangler::Net, q, 0, 200, false) < plain);
    assert_eq!(hold_ms(Entangler::Net, q, 0, 100, true), plain / 2);
    assert_eq!(hold_ms(Entangler::Lasso, q, 0, 100, false), LASSO_MS);
    assert_eq!(hold_ms(Entangler::Net, q, 0, 1000, true), HOLD_MS.0);
    let held = hold(Tangle::Netted, 10, 1000);
    assert_eq!(held.end, Some(10 + ms_ticks(1000)));
}
