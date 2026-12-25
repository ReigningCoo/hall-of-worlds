//! Holding things, as far as it is the inventory's: what a press picks up
//! (`press`), what letting go where it is would do (`aim`) and doing that
//! (`let_go`), and quick moves (`quick`; in a trade, `trade`'s), asked for by
//! the menu of choices' Quick move (`fab.rs`) or two taps. Following the
//! pointer, turning and when it is let go are `dom`'s (`HeldObject`), which
//! runs between `hold_items` and `aim_items`.

mod aim;
mod bench;
mod coat;
mod eat;
mod feed;
mod given;
mod let_go;
mod pour;
mod press;
mod quick;
mod read;
mod salt;
mod slot_at;
mod theirs;
mod tie;
mod trade;

use aim::aim_at;
pub(super) use bench::chest_open;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
pub(super) use eat::{drink_potion, eat_kind};
use let_go::let_go_of;
use press::take_presses;
use shared::wear::{Fit, WearRefused};
use slot_at::slot_at;

use super::bag_slots::BagSlotNode;
use super::body::{BodyNode, ClothesSlot};
use super::panels::{BinNode, DropNode, GridOwner, ItemCell, OpenGrids};
use super::split::{PickRow, Split, SplitCell};
use super::{Carried, HeldBy, Holding};
use crate::common::{
    DroppedOnText, GameView, GaveItem, HeldOverGifts, HeldOverText, HeldStock, OpenLantern,
    SpentEnergy, StockCell, TakesGifts, TakesItemText, TookItem, TouchGesture, UiPointer,
};
use crate::connection::ToServer;
use crate::dom::{Dom, Dropped, HeldObject};
use crate::widgets::ButtonPressed;

/// Whether it is worth asking to wear something: the server may know of magic this
/// client doesn't, which would make it fit.
pub(super) fn worth_wearing(check: Result<Fit, WearRefused>) -> bool {
    check.err().is_none_or(WearRefused::worth_trying)
}

/// What the thing in front may be: a grid, or the bin, the ground, the body, people
/// taking gifts, text to write an item into and the belt's bag slots.
#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub(super) struct Under<'w, 's> {
    grids: Query<'w, 's, &'static GridOwner>,
    marks: Query<
        'w,
        's,
        (
            Has<BinNode>,
            Has<DropNode>,
            Has<BodyNode>,
            Option<&'static TakesGifts>,
            Option<&'static TakesItemText>,
            Option<&'static BagSlotNode>,
            Option<&'static crate::common::companions::TakesGiven>,
        ),
    >,
    parents: Query<'w, 's, &'static ChildOf>,
    /// How big stacks may get.
    stacks: Res<'w, super::Stacks>,
    god: Res<'w, crate::common::GodMode>,
    /// The character's recipe book is on it: a scroll it has isn't read.
    sheet: Res<'w, crate::character::CharacterSheet>,
    /// The trade open: what is being bought takes room, and must be paid for.
    trading: Res<'w, crate::common::Trading>,
    /// The clothes' slots, for the Back row (`slot_at`).
    slots: Query<'w, 's, &'static ClothesSlot>,
    /// A companion's Character panel open (`theirs`).
    their: Res<'w, crate::common::companions::TheirGear>,
}

/// What letting go of something tells the server and the rest of the client.
#[derive(SystemParam)]
pub(super) struct Outbox<'w> {
    to_server: MessageWriter<'w, ToServer>,
    /// The trade open: what letting go in it asks (`trade`).
    trading: Res<'w, crate::common::Trading>,
    gave: MessageWriter<'w, GaveItem>,
    took: MessageWriter<'w, TookItem>,
    spent: MessageWriter<'w, SpentEnergy>,
    /// Changing clothes, and moving in or out of worn bags: their bars.
    dressing: (
        MessageWriter<'w, crate::common::Dressing>,
        MessageWriter<'w, crate::common::Rummaging>,
    ),
    stacks: Res<'w, super::Stacks>,
    on_text: (ResMut<'w, HeldOverText>, MessageWriter<'w, DroppedOnText>),
    /// Why a drop on the clothes was refused, and the rule it goes by.
    wear: (
        ResMut<'w, super::wear_note::WearNote>,
        Res<'w, crate::common::GodMode>,
        Res<'w, Time<Real>>,
        Res<'w, crate::common::Wording>,
    ),
    /// A quest item let go of over the ground, asked about first.
    quest_drop: ResMut<'w, super::quest_drop::QuestDrop>,
    /// What taking off each worn thing would leave of the own grid.
    strength: Res<'w, super::strength_room::StrengthRoom>,
    /// The character's recipe book is on it (`read`).
    sheet: Res<'w, crate::character::CharacterSheet>,
    /// A companion's Character panel open (`theirs`).
    their: Res<'w, crate::common::companions::TheirGear>,
}

/// Picking up with the mouse, and keeping what is held as it should be. In
/// `PreUpdate`, so what it takes reaches nothing else, before `dom` moves what
/// is held.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn hold_items(
    mut pressed: MessageReader<ButtonPressed>,
    cells: (
        Query<&ItemCell>,
        Query<&StockCell>,
        Query<&SplitCell>,
        Query<&PickRow>,
    ),
    pointer: Res<UiPointer>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    gesture: Res<TouchGesture>,
    (mut holding, mut object): (ResMut<Holding>, ResMut<HeldObject>),
    mut carried: ResMut<Carried>,
    mut open: ResMut<OpenGrids>,
    mut commands: Commands,
    mut dom: Dom,
    keys: Res<ButtonInput<KeyCode>>,
    mut split: ResMut<Split>,
    (time, mut lanterns): (Res<Time<Real>>, MessageWriter<OpenLantern>),
    (mut last_press, mut was_down): (Local<Option<(shared::id::Id, f64)>>, Local<bool>),
) {
    let now = time.elapsed_secs_f64();
    // (A right-click on an item opens the menu of choices, `fab_menu`, whose
    // Quick move sets `Holding::quick`; while holding, it turns what is held.)
    // Part of a stack lifted out (see `split`) goes back once nothing holds it.
    if HeldBy::of(&object).is_none() {
        holding.group = None;
        holding.counted = None;
        if carried.bypass_change_detection().0.settle_parts() {
            carried.set_changed();
        }
    }
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    // Widgets may have taken `just_pressed`.
    let new_press = mouse.pressed(MouseButton::Left) && !*was_down;
    *was_down = mouse.pressed(MouseButton::Left);
    let done = take_presses(
        &mut pressed,
        (&cells.0, &cells.1, &cells.2, &cells.3),
        &mut split,
        &mut mouse,
        (&mut holding, &mut object),
        &carried,
        &mut open,
        &mut commands,
        &mut dom,
        &mut last_press,
        &mut lanterns,
        (now, new_press, gesture.tap, pointer.0, shift),
    );
    if done {
        return;
    }
    let Some(held) = HeldBy::of(&object) else {
        return;
    };
    // Holding part of a stack: it lies on its own while held, even after the server
    // has said what is carried again.
    if holding.stock.is_none() {
        let held_id = held.item.id;
        match &holding.group {
            // Part of a counted stack, by its stand-in id, while the server knows
            // nothing of it.
            None if let Some((stack, count)) = holding.counted => {
                if carried.0.find(held_id).is_none() {
                    carried.0.lift_count(stack, count, &mut || held_id);
                }
            }
            Some((stack, items)) => {
                let lifted = carried.0.find(held.item.id).is_some_and(|item| {
                    item.count() as usize == items.len()
                        && item.members().all(|one| items.contains(&one.id))
                });
                if !lifted {
                    carried.0.lift_group(*stack, items);
                }
            }
            None if carried.0.find(held.item.id).is_none() => {
                carried.0.lift_part(held.item.id);
            }
            None => {}
        }
    }
    match holding.item(&carried.0) {
        // What is drawn following the pointer is the thing as it is now.
        Some(item) => object.keep_up(item),
        // The server says it has gone.
        None => holding.put_back(&mut object),
    }
}

/// What letting go of what is held would do, and doing it when `dom` says it
/// was let go. In `PreUpdate`, after `dom` has moved it.
#[allow(clippy::too_many_arguments)]
pub(super) fn aim_items(
    object: Res<HeldObject>,
    mut dropped: MessageReader<Dropped>,
    under: Under,
    view: Res<State<GameView>>,
    mut holding: ResMut<Holding>,
    mut carried: ResMut<Carried>,
    (mut over_gifts, mut held_stock): (ResMut<HeldOverGifts>, ResMut<HeldStock>),
    mut out: Outbox,
    open: Res<OpenGrids>,
) {
    over_gifts.0 = None;
    out.on_text.0.set_if_neq(HeldOverText(None));
    if let Some(from) = holding.quick.take()
        && HeldBy::of(&object).is_none()
        // While trading, into or out of the trade instead (`trade`).
        && !trade::quick_in_trade(&from, &carried.0, &mut out)
    {
        let mut bags = open.bags_open();
        bags.extend(chest_open(under.marks.iter().filter_map(|marks| marks.3)));
        quick::quick_move(
            from,
            &bags,
            &view,
            under.stacks.0,
            &mut holding,
            &mut carried,
            (&over_gifts, &mut held_stock),
            &mut out,
        );
    }
    // Noted for what draws by them.
    let held = HeldBy::of(&object);
    holding.held = held;
    holding.at = object.at;
    let from_stock = holding.stock.is_some();
    let stock = held.filter(|_| from_stock).map(|held| held.item.id);
    held_stock.set_if_neq(HeldStock(stock));
    // (An ability let go is `abilities`'.)
    let let_go = dropped.read().filter_map(|drop| {
        let held = HeldBy::from_thing(&drop.thing)?;
        Some((held, drop.at, drop.over))
    });
    let let_go = let_go.last();
    let now = held.map(|held| (held, object.at, object.over));
    let Some((subject, at, over)) = now.or(let_go) else {
        holding.aim = None;
        holding.stock = None;
        return;
    };
    let aim = aim_at(
        subject.item,
        (at, over),
        &holding,
        &carried,
        &under,
        &view,
        (&mut over_gifts, &mut out.on_text.0),
    );
    if held.is_some() {
        holding.aim = Some(aim);
        return;
    }
    holding.aim = None;
    if let Some(on) = out.on_text.0.0.take() {
        // Written in where it is let go; it goes back where it was.
        out.on_text.1.write(DroppedOnText {
            on,
            item: subject.item.id,
        });
        holding.stock = None;
        held_stock.set_if_neq(HeldStock(None));
        return;
    }
    let_go_of(
        subject,
        aim,
        &mut holding,
        &mut carried,
        (&over_gifts, &mut held_stock),
        &mut out,
    );
}
