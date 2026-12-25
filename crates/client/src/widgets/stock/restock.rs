//! What a stock grid holds after hearing from the server what there is.

use shared::item::{Item, Placed, Rotation};

use super::Gift;
use super::place::Taken;

/// Oldest first. Things without a time are older than time was kept.
fn oldest_first(items: &[Item]) -> Vec<&Item> {
    let mut items: Vec<&Item> = items.iter().collect();
    items.sort_by_key(|item| (item.made_at.map(|made| made.minute), item.id));
    items
}

/// The grid after hearing what there is. What there is no room for (it can only
/// be so long) is left out.
pub(super) fn restocked(
    columns: u8,
    old: &[Placed],
    items: &[Item],
    gifts: &[Gift],
) -> Vec<Placed> {
    // What was there stays where it was, as it is now: more may be known of it.
    let mut stock: Vec<Placed> = old
        .iter()
        .filter_map(|placed| {
            let item = items.iter().find(|item| item.id == placed.item.id)?;
            Some(Placed {
                item: item.clone(),
                ..placed.clone()
            })
        })
        .collect();
    let mut taken = Taken::of(columns, &stock);
    for item in oldest_first(items) {
        if stock.iter().any(|placed| placed.item.id == item.id) {
            continue;
        }
        let gift = gifts.iter().find(|gift| gift.item == item.id);
        let rotation = gift.map_or(Rotation::None, |gift| gift.rotation);
        let shape = item.shape().turned(rotation);
        let place = match gift {
            Some(gift) => taken.landing(shape, gift.wanted),
            None => taken.first_place(shape),
        };
        let Some((x, y)) = place else {
            continue;
        };
        let placed = Placed {
            item: item.clone(),
            x,
            y,
            rotation,
        };
        taken.add(&placed);
        stock.push(placed);
    }
    stock
}
