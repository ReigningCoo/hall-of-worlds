//! An archer's sidearm (mob combat abilities plan PR 1): a mob made with
//! something that shoots also carries a weapon for hand to hand, one it was
//! given already or one made for it (Claude's defaults: a goblin's knife, a
//! kobold's dagger, an orc's axe). One that has a holder for it
//! (`shared::sheath`) hangs at its belt, a plain belt put on for it if it
//! wears none and could; else (or too long for any holder) it goes in its
//! pack. Only if it could draw it (`stow::draw`).

use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Holder, Inventory, ItemKind, MadeAt, Quality, Rotation, StackLimits};
use shared::item_form::ItemForm;
use shared::ranged::HeldLauncher;
use shared::sheath::{Hanger, sheath_for};

use super::super::gear::fit_weapon;
use super::stow;
use crate::connections::made_for;
use crate::ids::new_id;

/// Gives `carrying`, holding something that shoots, a sidearm it can draw.
pub(in super::super) fn with_sidearm(carrying: &mut Inventory, made_at: MadeAt) {
    let held = carrying.held_launcher().filter(HeldLauncher::shoots);
    let Some(launcher) = held.map(|held| held.item.id) else {
        return;
    };
    // One given already is hung if it can be.
    if let Some(sidearm) = stow::sidearm_draw(carrying, launcher) {
        let mut trial = carrying.clone();
        hang(&mut trial, sidearm.weapon, made_at);
        if stow::sidearm_draw(&trial, launcher).is_some() {
            *carrying = trial;
        }
        return;
    }
    // A new one, rolled again a few times for one that hangs at the belt;
    // else the first that can be drawn from the pack.
    let mut packed = None;
    for _ in 0..ROLLS {
        let mut trial = carrying.clone();
        let kind = sidearm_of(trial.creature);
        let mut new = made_for(&trial, kind, None, false, Quality::Common, made_at);
        if !fit_weapon(&mut new, &trial) {
            continue;
        }
        let id = new.id;
        if trial.give(new, StackLimits::NONE, &mut new_id).is_err() {
            continue;
        }
        let hung = hang(&mut trial, id, made_at).is_some() && trial.is_sheathed(id);
        if stow::sidearm_draw(&trial, launcher).is_none() {
            continue;
        }
        if hung {
            *carrying = trial;
            return;
        }
        packed.get_or_insert(trial);
    }
    if let Some(trial) = packed {
        *carrying = trial;
    }
}

/// How many times a new sidearm is rolled for one that hangs at the belt.
const ROLLS: usize = 8;

/// The weapon a kind's archers carry for hand to hand.
fn sidearm_of(kind: CreatureKind) -> ItemKind {
    match kind {
        CreatureKind::Kobold => ItemKind::Dagger,
        CreatureKind::Orc => ItemKind::Axe,
        _ => ItemKind::Knife,
    }
}

/// Hangs carried `weapon` at the belt in a holder made for it, putting on a
/// belt first if needed. Changes nothing if any of it can't be done.
fn hang(carrying: &mut Inventory, weapon: Id, made_at: MadeAt) -> Option<()> {
    let item = carrying.find(weapon)?.clone();
    if carrying.is_sheathed(weapon) {
        return Some(());
    }
    let hanger = Hanger::for_weapon(item.kind)?;
    let mut after = carrying.clone();
    let common = Quality::Common;
    if !after.worn.iter().any(|worn| worn.kind == ItemKind::Belt) {
        let belt = made_for(&after, ItemKind::Belt, None, false, common, made_at);
        after.wear_new(belt).ok()?;
    }
    let mut holder = made_for(&after, hanger.kind(), None, false, common, made_at);
    // For the same size of wielder as the weapon, or it won't take it.
    holder.made.size = item.made.size;
    let form = sheath_for(&mut holder.id.seed().rng(), &item, common)?;
    holder.form = Some(ItemForm::Sheath(form));
    let id = holder.id;
    after.give(holder, StackLimits::NONE, &mut new_id).ok()?;
    let slot = after.tied_in(true).count() as u8;
    after.tie_bag(id, slot).ok()?;
    let inside = Holder::Inside(id);
    let (x, y, rotation) = after.first_place_for(weapon, inside, Rotation::None)?;
    after.move_item(weapon, inside, x, y, rotation).ok()?;
    *carrying = after;
    Some(())
}
