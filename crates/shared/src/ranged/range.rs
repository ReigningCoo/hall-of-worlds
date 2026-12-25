//! How far a shot could go now, for deciding when to shoot (ranged weapons
//! plan PR 6: the client's automatic Ranged Attack waits until an enemy is
//! in range with no wall between); the server decides what really happens.

use super::{ammo_to_use, loose};
use crate::dungeon::{Level, spots_are_clear};
use crate::item::Inventory;
use crate::spot::Spot;

/// How far, in units, what `inventory` holds would send a shot or throw now
/// by someone of `strength`: its momentum's range, or a flu-flu's cap.
/// `None` when there is nothing to shoot or throw (no ammunition left, or a
/// net or lasso, which harm nobody).
pub fn shot_range(inventory: &Inventory, strength: u16) -> Option<u64> {
    let held = inventory.held_launcher()?;
    let ammo = match held.ranged().filter(|_| held.shoots()) {
        Some(form) => {
            let (stack, _) = ammo_to_use(inventory, form)?;
            Some(*inventory.find(stack)?.top().ammo()?)
        }
        None => None,
    };
    let loosed = loose(&held, ammo.as_ref(), strength)?;
    let range = loosed.launch.range();
    Some(loosed.cap.map_or(range, |cap| cap.min(range)))
}

/// Whether a shot from `from` to `to` is worth taking: no wall or closed door
/// between, nor fog that hides `to` (which wouldn't stop the shot itself).
pub fn clear_shot(level: &Level, from: Spot, to: Spot) -> bool {
    spots_are_clear(level, from, to)
}
