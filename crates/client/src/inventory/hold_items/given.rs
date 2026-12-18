//! Giving something to one of the player's own companions by letting go of
//! it on its entry down the left (companions' home plan PR 7,
//! `common::companions::TakesGiven`): the top one of a carried stack, eaten,
//! drunk, read or learnt as `shared::companion::fed::given_use` says
//! (`CompanionAsk::Give`), one taken at once as the server will. What it
//! won't take snaps back, the line under the clothes saying why. The server
//! checks it again (reach, what its books hold), a refusal told as a
//! notice and the inventory put right. Only from what is carried, not the
//! ground (Claude's choice).

use bevy::prelude::*;
use shared::companion::fed::given_use;
use shared::companion::{CompanionAsk, CompanionRefusal};
use shared::id::Id;
use shared::item::Inventory;
use shared::lang::{Args, Lang};
use shared::protocol::ClientMessage;

use super::super::hold::Target;
use super::super::{Carried, HeldBy, Holding};
use super::Outbox;
use crate::common::companions::TakesGiven;
use crate::connection::ToServer;

/// What letting go of `held` on `given` would do.
pub(super) fn given_aim(
    carried: &Inventory,
    holding: &Holding,
    held: Id,
    given: TakesGiven,
) -> Target {
    let allowed = holding.stock.is_none() && refusal(carried, holding, held, given).is_none();
    Target::Companion { given, allowed }
}

/// The carried stack `held` is, or is part of.
fn stack_of(holding: &Holding, held: Id) -> Id {
    let group = holding.group.as_ref().map(|(stack, _)| *stack);
    let counted = holding.counted.map(|(stack, _)| stack);
    group.or(counted).unwrap_or(held)
}

/// Why `given` wouldn't take the top one of what is held, if it wouldn't.
fn refusal(
    carried: &Inventory,
    holding: &Holding,
    held: Id,
    given: TakesGiven,
) -> Option<CompanionRefusal> {
    let stack = stack_of(holding, held);
    let Some(item) = carried.find(stack) else {
        return Some(CompanionRefusal::WontEat);
    };
    if carried.is_worn(stack) || item.holds_quest_item() {
        return Some(CompanionRefusal::WontEat);
    }
    given_use(given.kind, given.creature, item).err()
}

/// Gives what is held to the companion it is let go of on: whether it was
/// (nothing else is then done with it).
pub(super) fn give_on(
    held: HeldBy,
    aim: Target,
    holding: &mut ResMut<Holding>,
    carried: &mut ResMut<Carried>,
    out: &mut Outbox,
) -> bool {
    let Target::Companion { given, allowed } = aim else {
        return false;
    };
    let stack = stack_of(holding, held.item.id);
    let why = match holding.stock.is_some() {
        true => Some(CompanionRefusal::WontEat),
        false => refusal(&carried.0, holding, held.item.id, given),
    };
    holding.group.take();
    holding.counted.take();
    if !allowed {
        let (note, _, time, wording) = &mut out.wear;
        let why = why.unwrap_or(CompanionRefusal::WontEat);
        note.say_words(words(&why, &wording.0), time.elapsed_secs_f64());
        return true;
    }
    let ask = CompanionAsk::Give {
        who: given.who,
        item: stack,
    };
    out.to_server.write(ToServer(ClientMessage::Companion(ask)));
    carried.0.take_one(stack, &mut || holding.stand_in());
    true
}

/// A refusal in the player's words (`companion.ftl`).
fn words(why: &CompanionRefusal, lang: &Lang) -> String {
    let args = (why.args().iter()).fold(Args::new(), |args, (key, value)| args.text(key, value));
    lang.render(why.key(), &args)
        .unwrap_or_else(|_| why.key().to_owned())
}
