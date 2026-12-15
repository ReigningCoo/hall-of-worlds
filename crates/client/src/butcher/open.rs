//! Coming to a body: a click or tap on it opens, if it is in reach
//! (`shared::ground::in_reach`, as a bag), the Character panel when it holds
//! things (they lie in reach as a bag's) and the Butcher panel when it has
//! parts left; or else walks to its cell and opens them on arriving; walking
//! anywhere else calls that off.

use bevy::prelude::*;
use shared::ground::in_reach;
use shared::id::Id;

use super::corpses::{Corpse, Corpses};
use super::panel::{ButcherPanel, open_panel};
use crate::common::{ClickMode, FaceTowards, PlayerSize, SpotPosition};
use crate::connection::ToServer;
use crate::dom::Dom;
use crate::inventory::OpenCharacter;
use crate::player::{Arrived, Player, TakeStep, TravelTo, Walking};
use crate::view3d::ClickedToken;

/// A corpse clicked some other way than on its token (the debug API).
#[derive(Message, Clone, Copy, Debug)]
pub(super) struct CorpseClicked(pub(super) Id);

/// What to open on a body: the Character panel on what it holds, the
/// Butcher panel on its parts (a click opens both; the menu of choices one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Opens {
    pub(super) loot: bool,
    pub(super) parts: bool,
}

impl Opens {
    pub(super) const BOTH: Self = Self {
        loot: true,
        parts: true,
    };
}

/// The corpse walked to, its cell and what to open there.
#[derive(Resource, Default)]
pub(super) struct Heading(pub(super) Option<(Id, (i64, i64), Opens)>);

/// Walking anywhere else, or a step of their own: they aren't going to it.
pub(super) fn change_of_mind(
    (mut steps, mut walking): (MessageReader<TakeStep>, MessageReader<Walking>),
    mut journeys: MessageReader<TravelTo>,
    mut heading: ResMut<Heading>,
) {
    let stepped = steps.read().count() + walking.read().count() > 0;
    let cell = heading.0.map(|(_, cell, _)| cell);
    let elsewhere = (journeys.read()).any(|journey| Some((journey.x, journey.y)) != cell);
    if stepped || elsewhere {
        heading.0 = None;
    }
}

/// What opening the panels needs.
pub(super) type Opening<'w, 's> = (
    ResMut<'w, ButcherPanel>,
    MessageWriter<'w, ToServer>,
    MessageWriter<'w, FaceTowards>,
    Dom<'w>,
    Commands<'w, 's>,
    MessageWriter<'w, OpenCharacter>,
);

/// Opens a body in reach: the Character panel on what it holds, the Butcher
/// panel on its parts, as far as `opens` asks; turning to it either way.
pub(super) fn open_body(
    (id, look): (Id, &shared::protocol::CorpseLook),
    opens: Opens,
    (panel, to_server, face, dom, commands, character): &mut Opening,
) {
    face.write(FaceTowards(look.at));
    if look.loot && opens.loot {
        character.write(OpenCharacter);
    }
    if look.parts && opens.parts {
        let name = super::corpses::dead_name(look);
        open_panel(panel, (id, name), to_server, dom, commands);
    }
}

/// A click or tap on a corpse: its panel at once in reach, else a walk to it.
pub(super) fn follow_click(
    (clicked, mode): (Res<ClickedToken>, Res<ClickMode>),
    (mut asked, found): (MessageReader<CorpseClicked>, Query<&Corpse>),
    corpses: Res<Corpses>,
    (player, size): (Single<&SpotPosition, With<Player>>, Res<PlayerSize>),
    mut heading: ResMut<Heading>,
    mut travel: MessageWriter<TravelTo>,
    mut opening: Opening,
) {
    let on_token = clicked.0.and_then(|entity| found.get(entity).ok());
    let asked = asked.read().last().map(|&CorpseClicked(id)| id);
    let Some(id) = on_token.map(|&Corpse(id)| id).or(asked) else {
        return;
    };
    let Some(look) = corpses.get(id).filter(|_| *mode == ClickMode::Normal) else {
        return;
    };
    let ways = (&mut *heading, &mut travel, &mut opening);
    open_or_walk(
        (id, look),
        Opens::BOTH,
        in_reach(size.0, player.0, look.at),
        ways,
    );
}

/// Opens a body at once when in reach, else walks to its cell to open it
/// there.
pub(super) fn open_or_walk(
    (id, look): (Id, &shared::protocol::CorpseLook),
    opens: Opens,
    reached: bool,
    (heading, travel, opening): (&mut Heading, &mut MessageWriter<TravelTo>, &mut Opening),
) {
    if reached {
        heading.0 = None;
        open_body((id, look), opens, opening);
    } else {
        let (x, y) = look.at.cell();
        heading.0 = Some((id, (x, y), opens));
        travel.write(TravelTo { x, y });
    }
}

/// Arriving at the corpse walked to opens its panel (a cell's middle reaches
/// all of it).
pub(super) fn open_on_arrival(
    mut arrivals: MessageReader<Arrived>,
    mut heading: ResMut<Heading>,
    corpses: Res<Corpses>,
    mut opening: Opening,
) {
    let Some(&Arrived { x, y }) = arrivals.read().last() else {
        return;
    };
    let Some((id, cell, opens)) = heading.0.take() else {
        return;
    };
    if let Some(look) = corpses.get(id).filter(|_| cell == (x, y)) {
        open_body((id, look), opens, &mut opening);
    }
}
