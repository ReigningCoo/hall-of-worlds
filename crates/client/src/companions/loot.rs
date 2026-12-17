//! Coming to one's own hireling lying knocked out (companions plan PR 13):
//! Open in the menu of choices, or a click or tap on it, opens the Character
//! panel on its gear, which the server shows its owner alone as if in a bag
//! where it lies (as `butcher` opens a body), once in reach
//! (`shared::ground::in_reach`); out of reach the player walks to its cell
//! first, opening it on arriving, and walking anywhere else calls that off.
//! Taking anything back costs it morale (the server's).

use bevy::prelude::*;
use shared::companion::CompanionKind;
use shared::ground::in_reach;
use shared::id::Id;

use crate::common::companions::OwnCompanions;
use crate::common::{
    ClickMode, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing, FaceTowards,
    KnockedOut, Other, PlayerSize, SpotPosition, fab_slot,
};
use crate::inventory::OpenCharacter;
use crate::player::{Arrived, Player, TakeStep, TravelTo, Walking};
use crate::view3d::ClickedToken;

const OPEN: &str = "companion.open";

/// The knocked-out hireling walked to, and its cell.
#[derive(Resource, Default)]
pub(super) struct Heading(Option<(Id, (i64, i64))>);

/// Tokens of creatures lying knocked out, with where they lie.
type Lying<'w, 's> = Query<'w, 's, (&'static Other, &'static SpotPosition), With<KnockedOut>>;

/// Whether `id` is one of the player's own hirelings.
fn own_hireling(owned: &OwnCompanions, id: Id) -> bool {
    owned
        .get(id)
        .is_some_and(|one| one.companion.kind == CompanionKind::Hireling)
}

/// Offers Open on one of the player's own hirelings lying knocked out.
pub(super) fn offer_open(
    mut menu: ResMut<FabMenu>,
    (owned, lying): (Res<OwnCompanions>, Lying),
    (player, size): (Single<&SpotPosition, With<Player>>, Res<PlayerSize>),
) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::OwnCompanion)) else {
        return;
    };
    let FabThing::Creature(id) = target.thing else {
        return;
    };
    let Some((_, at)) = lying.iter().find(|(other, _)| other.id == id) else {
        return;
    };
    if !own_hireling(&owned, id) {
        return;
    }
    let state = match in_reach(size.0, player.0, at.0) {
        true => FabState::Ready,
        false => FabState::OutOfReach("Too far".to_owned()),
    };
    let bag = FabIcon::Icon("lorc/swap-bag");
    menu.offer(FabItem::new(OPEN, bag, "Open", fab_slot::OPEN).with_state(state));
}

/// What opening or walking there needs.
type Going<'w> = (
    ResMut<'w, Heading>,
    MessageWriter<'w, TravelTo>,
    MessageWriter<'w, OpenCharacter>,
    MessageWriter<'w, FaceTowards>,
);

/// Opens it at once in reach, else walks to its cell to open it there.
fn open_or_walk(id: Id, at: shared::spot::Spot, reached: bool, going: &mut Going) {
    let (heading, travel, open, face) = going;
    if reached {
        heading.0 = None;
        face.write(FaceTowards(at));
        open.write(OpenCharacter);
    } else {
        let (x, y) = at.cell();
        heading.0 = Some((id, (x, y)));
        travel.write(TravelTo { x, y });
    }
}

/// Open picked, or a click or tap on the token: the Character panel on it.
pub(super) fn take_open(
    (mut chosen, clicked, mode): (MessageReader<FabChosen>, Res<ClickedToken>, Res<ClickMode>),
    (owned, lying, tokens): (Res<OwnCompanions>, Lying, Query<&Other, With<KnockedOut>>),
    (player, size): (Single<&SpotPosition, With<Player>>, Res<PlayerSize>),
    mut going: Going,
) {
    let picked = (chosen.read())
        .filter(|chosen| chosen.key == OPEN)
        .find_map(|chosen| match chosen.target.thing {
            FabThing::Creature(id) => Some(id),
            _ => None,
        });
    let on_token = (clicked.0)
        .filter(|_| *mode == ClickMode::Normal)
        .and_then(|entity| tokens.get(entity).ok())
        .map(|other| other.id);
    let Some(id) = picked.or(on_token).filter(|&id| own_hireling(&owned, id)) else {
        return;
    };
    let Some((_, at)) = lying.iter().find(|(other, _)| other.id == id) else {
        return;
    };
    open_or_walk(id, at.0, in_reach(size.0, player.0, at.0), &mut going);
}

/// Walking anywhere else, or a step of their own: they aren't going to it.
pub(super) fn change_of_mind(
    (mut steps, mut walking): (MessageReader<TakeStep>, MessageReader<Walking>),
    mut journeys: MessageReader<TravelTo>,
    mut heading: ResMut<Heading>,
) {
    let stepped = steps.read().count() + walking.read().count() > 0;
    let cell = heading.0.map(|(_, cell)| cell);
    let elsewhere = (journeys.read()).any(|journey| Some((journey.x, journey.y)) != cell);
    if stepped || elsewhere {
        heading.0 = None;
    }
}

/// Arriving at the hireling walked to opens it, if it still lies there.
pub(super) fn open_on_arrival(
    mut arrivals: MessageReader<Arrived>,
    lying: Lying,
    mut going: Going,
) {
    let Some(&Arrived { x, y }) = arrivals.read().last() else {
        return;
    };
    let Some((id, cell)) = going.0.0.take() else {
        return;
    };
    let found = lying.iter().find(|(other, _)| other.id == id);
    if let Some((_, at)) = found.filter(|_| cell == (x, y)) {
        open_or_walk(id, at.0, true, &mut going);
    }
}
