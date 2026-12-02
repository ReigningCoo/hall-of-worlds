use super::*;

#[test]
fn heavier_never_looks_emptier() {
    let mut last = Load::Flat;
    for grams in (0..30_000).step_by(50) {
        let load = Load::of_weight(grams);
        assert!(load >= last);
        last = load;
    }
    assert_eq!(Load::of_weight(0), Load::Flat);
    assert_eq!(last, Load::Bulging);
}

#[test]
fn anyone_in_a_cells_middle_reaches_all_of_it() {
    use crate::creature::Size;
    use crate::spot::{HALF_SPAN, Spot};
    let middle = Spot::middle_of((3, -2));
    let corner = middle.offset(HALF_SPAN - 1, HALF_SPAN - 1);
    for size in Size::ALL {
        assert!(in_reach(size, middle, corner), "{size:?}");
    }
    // Not the next cell's middle, for anyone up to Medium.
    let next = Spot::middle_of((4, -2));
    assert!(!in_reach(Size::Medium, middle, next));
}

#[test]
fn the_nearest_bag_in_reach() {
    use crate::creature::Size;
    use crate::spot::Spot;
    let at = Spot::new(0, 0);
    let bags = [Spot::new(200, 0), Spot::new(0, -100), Spot::new(900, 0)];
    assert_eq!(
        nearest_in_reach(Size::Medium, at, bags),
        Some(Spot::new(0, -100))
    );
    assert_eq!(
        nearest_in_reach(Size::Medium, at, [Spot::new(900, 0)]),
        None
    );
}

#[test]
fn logs_show_as_a_pile_of_up_to_three() {
    use crate::id::Id;
    use crate::material::Material;
    use crate::woodcutting::{new_kindling, new_log};
    let log = |n| new_log(Material::Oak, Id::for_test(n), None);
    let kindling = new_kindling(Material::Oak, 3, Id::for_test(9), None);
    let pile = |count| Load::Logs {
        wood: Material::Oak,
        count,
    };
    assert_eq!(Load::of(&[kindling.clone(), log(1)]), pile(1));
    assert_eq!(Load::of(&[log(1), log(2)]), pile(2));
    let many: Vec<Item> = (1..=7).map(log).collect();
    assert_eq!(Load::of(&many), pile(MOST_LOGS));
    assert!(!matches!(Load::of(&[kindling]), Load::Logs { .. }));
}

#[test]
fn ammunition_alone_shows_as_itself_up_to_three() {
    use crate::id::Id;
    use crate::item::ItemKind;
    use crate::item_form::ItemForm;
    use crate::ranged::roll_ammo;
    use crate::rng::Seed;
    let form = roll_ammo(&mut Seed::new(5).rng(), ItemKind::Arrow, None, None).expect("an arrow");
    let arrows = |n: u128, count: u32| {
        let mut item = Item::new(Id::for_test(n), ItemKind::Arrow);
        item.form = Some(ItemForm::Ammo(form));
        item.count = count;
        item
    };
    let pile = |count| Load::Ammo {
        make: form.make,
        shaft: form.shaft,
        count,
    };
    assert_eq!(Load::of(&[arrows(1, 1)]), pile(1));
    assert_eq!(Load::of(&[arrows(1, 1), arrows(2, 1)]), pile(2));
    assert_eq!(Load::of(&[arrows(1, 24)]), pile(MOST_AMMO));
    // With anything else, a bag.
    let log = crate::woodcutting::new_log(crate::material::Material::Oak, Id::for_test(3), None);
    assert!(!matches!(
        Load::of(&[arrows(1, 1), Item::new(Id::for_test(4), ItemKind::Bag)]),
        Load::Ammo { .. }
    ));
    assert!(matches!(Load::of(&[arrows(1, 1), log]), Load::Logs { .. }));
}

#[test]
fn a_shield_standing_there_shows_as_itself() {
    use crate::creature::Size;
    use crate::facing::Heading;
    use crate::id::Id;
    use crate::item::{ItemKind, Quality};
    use crate::item_form::{ItemOrder, make_item};
    use crate::rng::Seed;
    let order = ItemOrder::plain(ItemKind::Shield, Quality::Common);
    let mut new_id = || Id::for_test(2);
    let kind = crate::creature::CreatureKind::Human;
    let shield = make_item(
        &order,
        kind,
        Id::for_test(1),
        Seed::new(1),
        None,
        &mut new_id,
    );
    // Lying in a bag, it is only in the bag.
    assert!(!matches!(
        Load::of(std::slice::from_ref(&shield)),
        Load::Shield(_)
    ));
    let standing = shield.placed(Some(Heading::NORTH));
    let Load::Shield(placed) = Load::of(std::slice::from_ref(&standing)) else {
        panic!("a shield standing there");
    };
    assert_eq!(placed.heading, Heading::NORTH);
    assert_eq!(placed.size, Size::Medium);
    let taken = standing.placed(None);
    assert_eq!(taken.placed_heading(), None);
}
