//! The player's own long wind-ups on the stack of progress bars (action
//! feedback plan PR 3): an ability taking `LONG` or more to land (Fell Tree's
//! blows, Cut Kindling) shows a bar named for it (Repair's by its item
//! carried, on the bench or lying in reach, in
//! flavour words: `durability::repair_words`), filling as the server timed
//! it and finishing as it lands, called off with it. Spells have their own
//! (`cast_bar.rs`), and so do shots (`shot_bars.rs`); others' wind-ups aimed
//! at the player stay under their tokens (`entities`).

use bevy::prelude::*;
use shared::ability::Ability;
use shared::durability::{method, repair_words};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};

use crate::common::{BenchHere, ProgressAsk, ProgressFill};
use crate::connection::FromServer;
use crate::inventory::{Carried, GroundInReach};

/// The bar's key.
const KEY: &str = "wind-up";

/// Wind-ups at least this long, in seconds, get a bar.
pub(super) const LONG: f64 = 1.0;

/// Whether an ability's wind-up of `seconds` shows a bar.
pub(super) fn shows(ability: Ability, seconds: f64) -> bool {
    !matches!(ability, Ability::Magic | Ability::RangedAttack) && seconds >= LONG
}

/// What is carried, the bench faced and what lies in reach, for Repair's
/// words.
type Around<'w> = (
    Option<Res<'w, Carried>>,
    Option<Res<'w, BenchHere>>,
    Option<Res<'w, GroundInReach>>,
);

/// Opens a bar for each long wind-up the server starts; calls it off when
/// cancelled. A timed bar finishes by itself as the wind-up lands.
pub(super) fn show_wind_up_bar(
    mut from_server: MessageReader<FromServer>,
    (carried, bench, ground): Around,
    time: Res<Time>,
    mut open: Local<bool>,
    mut asks: MessageWriter<ProgressAsk>,
) {
    let now = time.elapsed_secs_f64();
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::AbilityStarted {
                who: None,
                ability,
                target,
                lands_in,
                ..
            } => {
                let seconds = f64::from(*lands_in) / ACTION_TICKS_PER_SECOND;
                *open = shows(*ability, seconds);
                if *open {
                    let fill = ProgressFill::timed(now, seconds);
                    let near = (bench.as_deref(), ground.as_deref());
                    let words = words(*ability, *target, carried.as_deref(), near);
                    asks.write(ProgressAsk::open(KEY, words, fill));
                }
            }
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Cancelled | Landed::Fizzled,
                ..
            } if *open => {
                *open = false;
                asks.write(ProgressAsk::Cancel(KEY.to_owned()));
            }
            ServerMessage::AbilityLanded { who: None, .. } => *open = false,
            _ => {}
        }
    }
}

/// The bar's words: the ability's name, or for Repair what is done to the
/// item it names, carried, on the bench here or lying in reach.
fn words(
    ability: Ability,
    target: Option<Id>,
    carried: Option<&Carried>,
    (bench, ground): (Option<&BenchHere>, Option<&GroundInReach>),
) -> String {
    let on_bench = || {
        let tools = bench?.tools()?.tools();
        tools.iter().find(|tool| Some(tool.id) == target)
    };
    let lying = || ground?.0.iter().find(|item| Some(item.id) == target);
    let carried = || carried?.0.find(target?);
    let item = (ability == Ability::Repair)
        .then(|| carried().or_else(on_bench).or_else(lying))
        .flatten();
    match item.and_then(|item| method(item).map(|how| (item, how))) {
        Some((item, how)) => repair_words(item, how),
        None => ability.name().to_owned(),
    }
}
