//! Dyes poured together blend (tailoring plan PR 2).

use super::*;
use crate::dye::Tint;
use crate::herb::Rgb;
use crate::id::Id;
use crate::item::{Item, ItemKind};
use crate::item_form::ItemForm;
use crate::potion::{BottleForm, Liquid};
use crate::vessel::{VesselForm, VesselKind};

fn dye(r: u8, b: u8, fixed: bool) -> Liquid {
    Liquid::Dye(Tint {
        colour: Rgb(r, 0, b),
        fixed,
    })
}

fn bottle_of(id: u128, liquid: Liquid) -> Item {
    Item {
        form: Some(ItemForm::Bottle(BottleForm::new(Some(liquid), 1))),
        ..Item::new(Id::for_test(id), ItemKind::Bottle)
    }
}

#[test]
fn dye_poured_into_dye_blends_by_the_millilitre() {
    let jug = Item {
        form: Some(ItemForm::Vessel(VesselForm::new(VesselKind::Jug))),
        ..Item::new(Id::for_test(1), ItemKind::Vessel)
    };
    let red = bottle_of(2, dye(200, 0, true));
    let blue = bottle_of(3, dye(0, 200, false));
    let jug = pour(&red, &jug, false).unwrap().into;
    let jug = pour(&blue, &jug, false).unwrap().into;
    let held = jug.vessel().unwrap();
    assert_eq!(held.ml, 200);
    assert_eq!(held.liquid, Some(dye(100, 100, false)));
}

#[test]
fn dye_still_refuses_other_liquids() {
    let jug = Item {
        form: Some(ItemForm::Vessel(
            VesselForm::new(VesselKind::Jug).full_of(Liquid::Water(crate::potion::Water::Plain)),
        )),
        ..Item::new(Id::for_test(1), ItemKind::Vessel)
    };
    let red = bottle_of(2, dye(200, 0, true));
    assert_eq!(pour(&red, &jug, false), Err(PourRefused::Different));
}
