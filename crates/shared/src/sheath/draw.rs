//! Drawing a weapon from a holder hung at the belt, and putting one back
//! (leatherwork plan PR 2, Claude's defaults for the owner to change): what
//! the Draw Weapon ability does, which the server checks by and the client
//! greys it out by. Both take `energy::drawing_cost`, half what taking a
//! weapon from a bag or putting it away there takes.

use crate::id::Id;
use crate::item::{Holder, Inventory, MoveRefused, Rotation, StackLimits};
use crate::wear::{Remover, WearAt, WearRefused};

/// What Draw Weapon did: the weapon put back, the one drawn, and the energy
/// it all took.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drawn {
    pub sheathed: Option<Id>,
    pub drawn: Option<Id>,
    pub cost: u32,
}

/// Why Draw Weapon did nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawRefused {
    /// Nothing sheathed to draw, and nothing held to put back.
    Nothing,
    /// The held weapon wouldn't go back into its holder.
    Sheathe(MoveRefused),
    /// The drawn one wouldn't go on (a curse in the way, no room for what
    /// came off).
    Wear(WearRefused),
}

impl Inventory {
    /// Puts this held weapon into this hung holder, wherever it fits: what it
    /// cost (`move_cost`, the drawing cost).
    pub fn sheathe(&mut self, id: Id, holder: Id) -> Result<u32, MoveRefused> {
        let to = Holder::Inside(holder);
        let (x, y, rotation) =
            (self.first_place_for(id, to, Rotation::None)).ok_or(MoveRefused::NoRoom)?;
        let cost = self.move_cost(id, to);
        self.move_item(id, to, x, y, rotation)?;
        Ok(cost)
    }

    /// Draw Weapon: a held weapon with an empty holder hung for it goes back
    /// first (the first held one that has), then the weapon sheathed in the
    /// next hung holder after that one (from the first, if none went back) is
    /// drawn into a hand, as putting it on would (`wear_swapping_at`). So one
    /// sheathed weapon is drawn and put back in turn, and two take turns in
    /// the hand. `god` puts back even what won't come off (dev tools).
    /// Changes nothing when refused.
    pub fn draw_weapon(&mut self, god: bool, limits: StackLimits) -> Result<Drawn, DrawRefused> {
        let mut after = self.clone();
        let mut drawn = Drawn::default();
        let held = (after.worn.iter()).filter(|item| item.is_held());
        let held: Vec<Id> = held.map(|item| item.id).collect();
        let back = (held.into_iter()).find_map(|id| Some((id, after.sheath_for_held(id)?)));
        if let Some((weapon, holder)) = back {
            if !god && !after.may_remove(weapon, Remover::Wearer) {
                return Err(DrawRefused::Wear(WearRefused::Stuck(weapon)));
            }
            drawn.cost += after
                .sheathe(weapon, holder)
                .map_err(DrawRefused::Sheathe)?;
            drawn.sheathed = Some(weapon);
        }
        let hung: Vec<Id> = after.tied_in(true).map(|holder| holder.id).collect();
        let put_back = back.map(|(_, holder)| holder);
        let start = put_back
            .and_then(|holder| hung.iter().position(|&id| id == holder))
            .map_or(0, |at| at + 1);
        let next = (0..hung.len())
            .map(|step| hung[(start + step) % hung.len()])
            .filter(|&holder| Some(holder) != put_back)
            .find_map(|holder| after.sheathed_in(holder).map(|weapon| weapon.id));
        if let Some(weapon) = next {
            let swapped = after.wear_swapping_at(weapon, WearAt::Usual, god, limits);
            drawn.cost += swapped.map_err(DrawRefused::Wear)?.cost;
            drawn.drawn = Some(weapon);
        }
        if drawn.sheathed.is_none() && drawn.drawn.is_none() {
            return Err(DrawRefused::Nothing);
        }
        *self = after;
        Ok(drawn)
    }
}
