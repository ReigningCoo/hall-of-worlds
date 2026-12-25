//! The Way Inn's bar (tutorial plan PR 4): its barkeeps sell a short menu
//! of drinks, each a vessel filled from the inn's stock, which never runs
//! out. They trade as a shop does (`ShopTrade`, the same rates and sums),
//! as a tavern (`BAR_SHOP`), but the only thing they, and the
//! waiters, buy is an empty vessel sold at the bar, back for its deposit
//! (owner): what was paid for it apart from its drink.

use crate::fermentation::{Base, Drink, Mash, ferment, tolerance};
use crate::fruit::Fruits;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::potion::Liquid;
use crate::site::BuildingKind;
use crate::value::{FINE_PER_COPPER, total};
use crate::vegetable::Vegetables;
use crate::vessel::{VesselForm, VesselKind};

use super::{Rates, shop_asks};

/// The kind of shop a bar trades as.
pub const BAR_SHOP: BuildingKind = BuildingKind::Tavern;

/// One drink on the menu: the vessel it comes in, what that is made of, and
/// what it is fermented from.
struct OnMenu {
    vessel: VesselKind,
    material: Material,
    base: Base,
}

/// The menu, in the order it is shown: a tankard of ale first (the
/// tutorial's), then cider and wine by the cup (Claude's choice).
fn menu() -> [OnMenu; 3] {
    [
        OnMenu {
            vessel: VesselKind::Tankard,
            material: Material::Oak,
            base: Base::Grain("barley".to_owned()),
        },
        OnMenu {
            vessel: VesselKind::Cup,
            material: Material::Earthenware,
            base: Base::Fruit("apple".to_owned()),
        },
        OnMenu {
            vessel: VesselKind::Cup,
            material: Material::Earthenware,
            base: Base::Fruit("grape".to_owned()),
        },
    ]
}

/// The bar's stock as items with new ids, one of each drink, full: a
/// tankard of ale, a cup of cider and a cup of wine. Anything that can't be
/// fermented (a server without barley, apples or grapes) is left out.
pub fn bar_menu(new_id: &mut impl FnMut() -> Id) -> Vec<Item> {
    (menu().into_iter())
        .filter_map(|on| {
            let drink = drink(&on.base)?;
            let form = VesselForm::new(on.vessel)
                .made_of(on.material)
                .full_of(Liquid::Drink(Box::new(drink)));
            let mut item = Item::new(new_id(), ItemKind::Vessel);
            item.quality = Some(Quality::Common);
            item.form = Some(ItemForm::Vessel(form));
            Some(item)
        })
        .collect()
}

/// What `item`, just sold at the bar, was as a vessel alone, in whole copper:
/// its deposit. Less by the same share when less was `paid` than was `due`
/// (a haggle), so it is never more than was given for it.
pub(super) fn deposit_of(item: &Item, rates: Rates, (paid, due): (i64, i64)) -> Option<u32> {
    let empty = crate::cooking::drawn(item, u32::MAX);
    empty.vessel()?;
    let full = shop_asks(total(&empty), rates) / FINE_PER_COPPER;
    let copper = match paid < due && due > 0 {
        true => full * paid.max(0).unsigned_abs() / due.unsigned_abs(),
        false => full,
    };
    u32::try_from(copper).ok().filter(|&copper| copper > 0)
}

/// `base` fermented with a Common yeast: a sheaf of grain to the litre, or
/// the fruit's own juice.
fn drink(base: &Base) -> Option<Drink> {
    let mash = match base {
        Base::Grain(key) => Mash::grain(Vegetables::built_in().get(key)?, 7, 1000)?,
        Base::Fruit(key) => Mash::juice(Fruits::built_in().get(key)?, 1000)?,
    };
    let fermented = ferment(&mash, tolerance(Quality::Common))?;
    Some(Drink::new(base.clone(), &fermented, Quality::Common))
}
