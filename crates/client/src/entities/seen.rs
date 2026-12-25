//! Someone told of by the server (`ServerMessage::EntitySeen`): a new token,
//! or, for someone already on the map told of again (their gear, light,
//! feeling or kind changed), what is new put on the token they have, so they
//! go on walking, fighting and flinching as they were.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::mob::EntityLook;
use shared::protocol::Stretch;
use shared::spot::Spot;

use super::dressed::{self, Drawing};
use super::morph::{Morphing, SeenLooks};
use super::moving::{self, Goal};
use super::{Others, attitude, companion, hover_name, marked, picture, picture_size};
use crate::common::{
    Companioned, Facing, Icon, MapPosition, Other, OwnGroup, SpotPosition, Token, Wording,
};

/// Where each other is, and where they are going.
type Places<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut MapPosition,
        &'static mut SpotPosition,
        &'static mut Goal,
    ),
    With<Other>,
>;

/// What each was last seen as.
type Known<'w, 's> = Query<
    'w,
    's,
    (
        &'static Other,
        &'static SeenLooks,
        Option<&'static Companioned>,
    ),
>;

/// What showing someone seen needs.
#[derive(SystemParam)]
pub(super) struct Seeing<'w, 's> {
    places: Places<'w, 's>,
    known: Known<'w, 's>,
    morphing: Query<'w, 's, &'static mut Morphing>,
    drawing: Drawing<'w>,
    wording: Res<'w, Wording>,
    group: Res<'w, OwnGroup>,
}

impl Seeing<'_, '_> {
    /// Shows someone as `look` says they are; `now` is the app's time.
    pub(super) fn seen(
        &mut self,
        commands: &mut Commands,
        others: &mut Others,
        on_level: bool,
        look: &EntityLook,
        now: f64,
    ) {
        let token = match others.0.get(&look.id) {
            Some(&token) => {
                self.told_again(commands, token, on_level, look);
                token
            }
            None => {
                let (at, smooth) = moving::placed(on_level, (look.x, look.y));
                // Where the server has it (units on a level).
                let spot = SpotPosition(Spot::new(look.x, look.y));
                let new = (at, spot, smooth, Goal::still(smooth));
                let token = commands.spawn(new).id();
                others.0.insert(look.id, token);
                token
            }
        };
        commands.entity(token).insert((
            Other {
                id: look.id,
                kind: look.kind,
                feeling: look.feeling,
                player: look.name.is_some() && look.companion.is_none(),
                never_trades: look.never_trades,
                size: look.size.unwrap_or(look.kind.def().size),
            },
            Facing(look.heading),
            Token {
                size: picture_size(look.kind),
                base: look.size.unwrap_or(look.kind.def().size),
                attitude: attitude(look.feeling),
                standing: true,
                ..default()
            },
            Icon(picture(look.kind).into()),
            SeenLooks(look.appearance.clone()),
            hover_name::hover_name(look, self.group.me, &self.wording.0),
        ));
        marked::mark(commands, token, look);
        let was = self.known.get(token).ok();
        let was_out = was.map(|(.., c)| c.is_some_and(|c| c.companion.out));
        companion::mark(commands, token, look, was_out, now as f32);
        self.dress(commands, token, look, now);
    }

    /// Someone already on the map: they go on from where they are shown to
    /// where they are now.
    fn told_again(
        &mut self,
        commands: &mut Commands,
        token: Entity,
        on_level: bool,
        look: &EntityLook,
    ) {
        let (at, smooth) = moving::placed(on_level, (look.x, look.y));
        let spot = Spot::new(look.x, look.y);
        let goal = match self.places.get(token) {
            Ok((_, was, _)) if was.0 == spot => return,
            Ok((.., goal)) => goal.moved_to(smooth),
            Err(_) => Goal::still(smooth),
        };
        self.put(commands, token, (at, SpotPosition(spot), goal));
    }

    /// Someone goes along a stretch.
    pub(super) fn moved(
        &mut self,
        commands: &mut Commands,
        others: &Others,
        on_level: bool,
        stretch: &Stretch,
    ) {
        let Some(&token) = others.0.get(&stretch.id) else {
            return;
        };
        let (at, goal) = moving::stretch(on_level, stretch);
        let spot = SpotPosition(Spot::new(stretch.to.0, stretch.to.1));
        self.put(commands, token, (at, spot, goal));
    }

    /// Puts someone here, on their way to `goal`. One first seen this same
    /// frame isn't there to change yet (commands are applied after the
    /// system), so it is told by a command too, after the one that makes it.
    fn put(
        &mut self,
        commands: &mut Commands,
        token: Entity,
        (at, spot, goal): (MapPosition, SpotPosition, Goal),
    ) {
        match self.places.get_mut(token) {
            Ok((mut was_at, mut was_spot, mut was_goal)) => {
                (*was_at, *was_spot, *was_goal) = (at, spot, goal);
            }
            Err(_) => {
                commands.entity(token).insert((at, spot, goal));
            }
        }
    }

    /// Shows their model as they are dressed now, changing into it if they
    /// were seen as another kind.
    fn dress(&mut self, commands: &mut Commands, token: Entity, look: &EntityLook, now: f64) {
        let picture = self.drawing.dressed_at(
            look.kind,
            (look.gender, look.stage, look.size),
            &look.appearance,
            &look.worn,
        );
        let was = self.known.get(token).ok();
        let morph = was.filter(|(other, ..)| other.kind != look.kind).and_then(
            |(other, SeenLooks(appearance), _)| {
                let from = (other.kind, appearance);
                let to = (look.kind, &look.appearance);
                self.drawing.morph(from, to, picture.clone(), now)
            },
        );
        if let Some(morph) = morph {
            commands.entity(token).insert(morph);
        } else if let Ok(mut morphing) = self.morphing.get_mut(token) {
            // Still changing: it ends on this.
            morphing.then = picture;
        } else {
            dressed::show(commands, token, picture);
        }
    }
}

#[cfg(test)]
mod tests;
