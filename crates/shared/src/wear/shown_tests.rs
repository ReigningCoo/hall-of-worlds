use crate::blunt::{Hidden, commission_blunt};
use crate::clothing::ClothingForm;
use crate::creature::Size;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality};
use crate::item_form::{ItemForm, Limits};
use crate::rng::Seed;

/// A blunt weapon others see has no hidden part: a makila's spike stays its
/// wielder's secret.
#[test]
fn a_held_blunt_weapon_is_seen_without_its_hidden_part() {
    let mut rng = Seed::new(1).derive("shown").rng();
    let limits = Limits::default();
    let rolled = commission_blunt(&mut rng, "Makila", Quality::Common, Size::Medium, &limits)
        .expect("a makila");
    assert_ne!(rolled.form.hidden, Hidden::None);
    let form = ItemForm::Blunt(Box::new(rolled.form));
    assert!(form.drawn_held());
    let ItemForm::Blunt(seen) = form.as_seen() else {
        panic!("still a blunt weapon");
    };
    assert_eq!(seen.hidden, Hidden::None);
    assert_eq!(seen.head_kind, rolled.form.head_kind);
    assert_eq!(seen.handle, rolled.form.handle);
}

/// A cloak, which has no form of its own, is shown on its wearer's back.
#[test]
fn a_worn_cloak_is_shown() {
    let mut inventory = Inventory::default();
    let item = Item::new(Id::for_test(1), ItemKind::Cloak);
    inventory.worn.push(item);
    let shown = inventory.shown();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].form, ItemForm::Clothing(ClothingForm::CLOAK));
}
