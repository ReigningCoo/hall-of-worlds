//! Clothes and bags wearing slowly with use (durability plan PR 4): clothes
//! while worn, bags while worn or carried, by the seconds of playtime.

use super::{WearOwed, Wears, Worn, toughness, wears};
use crate::item::{Inventory, Item, Placed};

/// Wear on a Common garment or bag for a second of playtime worn or
/// carried, in thousandths of a hundredth of a percent (Claude's first
/// guess): about 200 hours to wear one out.
pub const TIME_WEAR: u32 = 14;

/// What `secs` seconds wear `item` by while `worn`, in thousandths of a
/// hundredth: clothes only while worn, bags worn or carried, ÷ toughness.
pub fn time_wear(item: &Item, worn: bool, secs: u32) -> u32 {
    let wearing = match wears(item.kind) {
        Some(Wears::Clothes) => worn,
        Some(Wears::Bag) => true,
        _ => false,
    };
    match wearing {
        true => TIME_WEAR * secs * 100 / u32::from(toughness(item.quality)),
        false => 0,
    }
}

impl Inventory {
    /// `secs` seconds of playtime pass for the clothes worn and the bags
    /// worn or carried (bags inside bags too).
    pub fn wear_with_time(&mut self, owed: &mut WearOwed, secs: u32) -> Worn {
        let mut wearing = Vec::new();
        for item in self.worn.iter().chain(&self.bag_slots) {
            wearing.push((item.id, time_wear(item, true, secs)));
            carried(&item.contents, secs, &mut wearing);
        }
        carried(&self.items, secs, &mut wearing);
        (wearing.into_iter().filter(|&(_, wear)| wear > 0))
            .fold(Worn::default(), |done, (id, wear)| {
                done.and(owed.wear(self, id, wear))
            })
    }
}

/// The wear on everything carried in `placed`, and inside it.
fn carried(placed: &[Placed], secs: u32, wearing: &mut Vec<(crate::id::Id, u32)>) {
    for placed in placed {
        wearing.push((placed.item.id, time_wear(&placed.item, false, secs)));
        carried(&placed.item.contents, secs, wearing);
    }
}
