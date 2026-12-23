//! Bodies in the menu of choices (`common::FabMenu`): a corpse is `Corpse`
//! (found here from its token), with Butcher (the Butcher panel on its parts)
//! and Open (the Character panel on what it holds), each greyed when there is
//! nothing for it and out of reach when too far, walking there when picked as
//! a click does.

use bevy::prelude::*;
use shared::ground::in_reach;

use super::corpses::{Corpse, Corpses};
use super::open::{Heading, Opening, Opens, open_or_walk};
use crate::common::{
    FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing, PlayerSize,
    SpotPosition, fab_slot,
};
use crate::player::{Player, TravelTo};

const BUTCHER: &str = "corpse.butcher";
const OPEN: &str = "corpse.open";

/// A menu just opened: a body's token is a corpse.
pub(super) fn find_corpses(mut menu: ResMut<FabMenu>, bodies: Query<&Corpse>) {
    let Some(open) = menu.fresh_mut() else {
        return;
    };
    for thing in &mut open.things {
        if let FabThing::Token(token) = thing.thing
            && bodies.contains(token)
        {
            thing.categories.add(FabCategory::Corpse);
        }
    }
}

/// The corpse the menu is about.
fn corpse_of(menu: &FabMenu, bodies: &Query<&Corpse>) -> Option<shared::id::Id> {
    let target = menu.target().filter(|t| t.has(FabCategory::Corpse))?;
    let FabThing::Token(token) = target.thing else {
        return None;
    };
    bodies.get(token).ok().map(|&Corpse(id)| id)
}

/// Offers Butcher and Open on a corpse, but nothing on a void creature's.
pub(super) fn offer_corpse(
    mut menu: ResMut<FabMenu>,
    (bodies, corpses): (Query<&Corpse>, Res<Corpses>),
    (player, size): (Single<&SpotPosition, With<Player>>, Res<PlayerSize>),
) {
    let look = corpse_of(&menu, &bodies).and_then(|id| corpses.get(id));
    let Some(look) = look.filter(|look| !look.void) else {
        return;
    };
    let near = in_reach(size.0, player.0, look.at);
    let state = |has: bool, none: &str| match (has, near) {
        (false, _) => FabState::Unable(none.to_owned()),
        (true, false) => FabState::OutOfReach("Too far".to_owned()),
        (true, true) => FabState::Ready,
    };
    let knife = FabIcon::Icon("lorc/meat-cleaver");
    let butcher = FabItem::new(BUTCHER, knife, "Butcher", fab_slot::BUTCHER);
    menu.offer(butcher.with_state(state(look.parts, "Nothing left to take")));
    let bag = FabIcon::Icon("lorc/swap-bag");
    let open = FabItem::new(OPEN, bag, "Open", fab_slot::OPEN);
    menu.offer(open.with_state(state(look.loot, "Nothing in it")));
}

/// Butcher or Open picked: that panel, at once in reach or once walked there.
pub(super) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    (bodies, corpses): (Query<&Corpse>, Res<Corpses>),
    (player, size): (Single<&SpotPosition, With<Player>>, Res<PlayerSize>),
    mut heading: ResMut<Heading>,
    mut travel: MessageWriter<TravelTo>,
    mut opening: Opening,
) {
    for chosen in chosen.read() {
        let opens = match chosen.key.as_str() {
            BUTCHER => Opens {
                loot: false,
                parts: true,
            },
            OPEN => Opens {
                loot: true,
                parts: false,
            },
            _ => continue,
        };
        let FabThing::Token(token) = chosen.target.thing else {
            continue;
        };
        let Ok(&Corpse(id)) = bodies.get(token) else {
            continue;
        };
        let Some(look) = corpses.get(id) else {
            continue;
        };
        let near = in_reach(size.0, player.0, look.at);
        open_or_walk(
            (id, look),
            opens,
            near,
            (&mut heading, &mut travel, &mut opening),
        );
    }
}
