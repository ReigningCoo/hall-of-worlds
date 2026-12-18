//! `Have`: what a mob already has, which a thing on the ground is judged
//! against (mob combat abilities plan PR 7): what it holds and wears, what
//! it shoots and how much it has left, its potions, and whether it casts.

use shared::combat::Wielded;
use shared::creature::CreatureKind;
use shared::grimoire::Grimoire;
use shared::item::{Inventory, Item};
use shared::ranged::RangedForm;
use shared::sheet::Attributes;

use super::super::Mob;

/// The room a trial inventory has for what comes off, so only what can't be
/// worn stops a swap being judged.
const ROOMY: (u8, u8) = (32, 32);

/// What a mob has, as far as looting goes.
pub(in crate::entities) struct Have<'a> {
    pub kind: CreatureKind,
    /// How big it is (`Mob::size`: a split half its own), for what it lifts.
    pub size: shared::creature::Size,
    /// Its attributes with what it wears', for what items ask of it.
    pub attributes: &'a Attributes,
    pub worn: &'a [Item],
    pub wielded: Wielded,
    /// It holds something that shoots, so wants no weapon for its hands.
    pub shooting: bool,
    /// What it shoots with (held or put away) and how many it has left.
    pub shoots: Option<(&'a RangedForm, u32)>,
    /// How many bottles of potions it carries.
    pub potions: u32,
    pub caster: bool,
}

impl<'a> Have<'a> {
    /// What `mob` has; whether it casts by `grimoire` (`MobMagic`).
    pub(in crate::entities) fn of(mob: &'a Mob, grimoire: &Grimoire) -> Self {
        let archery = mob.archery.as_ref();
        Self {
            kind: mob.kind,
            size: mob.size(),
            attributes: &mob.attributes,
            worn: &mob.worn,
            wielded: mob.wielded,
            shooting: archery.is_some_and(|archery| archery.in_hand()),
            shoots: archery.and_then(|archery| archery.shoots()),
            potions: (mob.fight.drink.potions.iter())
                .map(|potion| potion.count)
                .sum(),
            caster: mob.magic(grimoire).is_some(),
        }
    }

    /// What it wears as an inventory with room for what comes off, to try
    /// putting something on.
    pub(super) fn dressed(&self) -> Inventory {
        Inventory {
            creature: self.kind,
            outfitted: true,
            size: ROOMY,
            worn: self.worn.to_vec(),
            ..Inventory::default()
        }
    }
}

/// `item` put on over `gear`, taking off whatever is in its way (as a
/// player's swap does, `Inventory::wear_new_swapping`, but nothing put in
/// the pack): the gear after and what came off, or `item` back if it can't
/// go on, or would take off something locked.
#[allow(clippy::result_large_err)] // Handing it back whole is the point.
pub(super) fn put_on(gear: &Inventory, item: Item) -> Result<(Inventory, Vec<Item>), Item> {
    let mut trial = gear.clone();
    trial.size = ROOMY;
    let limits = shared::item::StackLimits::NONE;
    let Ok(swapped) = trial.wear_new_swapping(item.clone(), false, limits) else {
        return Err(item);
    };
    let mut after = gear.clone();
    let mut off = Vec::new();
    for id in swapped.taken_off {
        let Some(at) = after.worn.iter().position(|worn| worn.id == id) else {
            return Err(item);
        };
        // What its owner locked on it stays on (companions' home plan PR 2).
        if after.worn[at].locked {
            return Err(item);
        }
        off.push(after.worn.remove(at).taken_off());
    }
    if after.wear_new(item.clone()).is_err() {
        return Err(item);
    }
    Ok((after, off))
}
