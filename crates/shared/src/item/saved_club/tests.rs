//! Old ranged throwing clubs loading as blunt clubs.

use crate::blunt::Family;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::ranged::{Design, RangedForm};

/// A ranged throwing club as one was saved before blunt weapons plan PR 4.
fn old(design: Design, main: Material) -> Item {
    let mut item = Item::new(Id::for_test(7), ItemKind::ThrowingClub);
    item.quality = Some(Quality::Rare);
    item.form = Some(ItemForm::Ranged(RangedForm {
        design,
        length: 700,
        draw: 0,
        main,
        second: None,
        profile: None,
        spanning: None,
        count: 0,
        generic_only: false,
    }));
    item
}

fn reload(item: &Item) -> Item {
    ron::from_str(&ron::to_string(item).expect("written")).expect("read")
}

#[test]
fn saved_throwing_clubs_load_as_blunt_clubs_keeping_their_wood() {
    for (design, name) in [
        (Design::Knobkerrie, "Knobkerrie"),
        (Design::Rungu, "Rungu"),
        (Design::Waddy, "Waddy"),
        (Design::ThrowingClub, "Throwing Club"),
    ] {
        let loaded = reload(&old(design, Material::Mopane));
        assert_eq!(loaded.kind, ItemKind::Club, "{name}");
        assert_eq!(loaded.quality, Some(Quality::Rare));
        assert_eq!(loaded.id, Id::for_test(7));
        let Some(ItemForm::Blunt(club)) = &loaded.form else {
            panic!("{name} as a blunt club");
        };
        assert_eq!((club.family, club.name()), (Family::Club, name));
        assert_eq!(club.haft_material, Material::Mopane);
        assert!(loaded.held_launcher_of().is_some(), "{name} still thrown");
        assert_eq!(reload(&loaded), loaded, "loads the same again");
    }
}

#[test]
fn throwing_sticks_stay_ranged() {
    let loaded = reload(&old(Design::Kylie, Material::Acacia));
    assert_eq!(loaded.kind, ItemKind::ThrowingClub);
    assert!(matches!(&loaded.form, Some(ItemForm::Ranged(form)) if form.design == Design::Kylie));
}

impl Item {
    fn held_launcher_of(&self) -> Option<crate::ranged::HeldLauncher<'_>> {
        crate::ranged::HeldLauncher::of(self)
    }
}
