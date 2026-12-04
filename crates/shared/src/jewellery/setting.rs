//! Gems in a ring's or necklace's settings (jewellery plan PR 2): the
//! Burnisher takes them out and sets them (`item_form::Setting::takes`).
//! Settings stay when their gem is taken out.

use crate::item::Item;
use crate::item_form::{ItemForm, Setting};

/// Why gems can't be set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetRefused {
    /// It isn't a ring or necklace.
    NotJewellery,
    /// The gem at this place in the list has no empty setting that takes it.
    NoRoom(usize),
}

/// A ring's or necklace's settings, if it is one.
pub fn settings_mut(item: &mut Item) -> Option<&mut Vec<Setting>> {
    match &mut item.form {
        Some(ItemForm::Ring(ring)) => Some(&mut ring.settings),
        Some(ItemForm::Necklace(necklace)) => Some(&mut necklace.settings),
        _ => None,
    }
}

/// The same, to read.
pub fn settings_of(item: &Item) -> Option<&[Setting]> {
    match &item.form {
        Some(ItemForm::Ring(ring)) => Some(&ring.settings),
        Some(ItemForm::Necklace(necklace)) => Some(&necklace.settings),
        _ => None,
    }
}

/// Takes every gem out of `item`, giving them back in their settings' order.
pub fn unset(item: &mut Item) -> Vec<Item> {
    let Some(settings) = settings_mut(item) else {
        return Vec::new();
    };
    settings.iter_mut().filter_map(|s| s.gem.take()).collect()
}

/// Where each of `gems` would go: the first empty setting that takes it, in
/// order; refused, naming the first gem with no room.
pub fn places_for(settings: &[Setting], gems: &[&Item]) -> Result<Vec<usize>, SetRefused> {
    let mut taken: Vec<bool> = settings.iter().map(|s| s.gem.is_some()).collect();
    let mut places = Vec::with_capacity(gems.len());
    for (index, gem) in gems.iter().enumerate() {
        let place = (0..settings.len())
            .find(|&at| !taken[at] && settings[at].takes(gem))
            .ok_or(SetRefused::NoRoom(index))?;
        taken[place] = true;
        places.push(place);
    }
    Ok(places)
}

/// Sets `gems` into `item`'s empty settings (`places_for`), changing nothing
/// when refused.
pub fn set_gems(item: &mut Item, gems: Vec<Item>) -> Result<(), SetRefused> {
    let settings = settings_mut(item).ok_or(SetRefused::NotJewellery)?;
    let refs: Vec<&Item> = gems.iter().collect();
    let places = places_for(settings, &refs)?;
    for (gem, place) in gems.into_iter().zip(places) {
        settings[place].gem = Some(gem);
    }
    Ok(())
}

/// Sets `gems` into a newly finished `item` (`make`): its rolled gems
/// discarded, each given gem in the next setting made for it (resized to the
/// stone: the setting is made round it), the rest left empty.
pub fn set_made(item: &mut Item, gems: Vec<Item>) {
    let Some(settings) = settings_mut(item) else {
        return;
    };
    settings.iter_mut().for_each(|setting| setting.gem = None);
    for (setting, gem) in settings.iter_mut().zip(gems) {
        setting.size = gem.made.size;
        setting.gem = Some(gem);
    }
}
