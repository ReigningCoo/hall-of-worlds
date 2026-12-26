//! What else is known of someone in sight, on their `Other`: a staff mark, a
//! lantern's light, sneaking, flying, how old they are, an inn title, a void
//! skin, a boss's rank and look. Told of again, what no longer holds is taken
//! off.

use bevy::prelude::*;
use shared::mob::EntityLook;

use super::boss_look::SeenBoss;
use super::health_bars::Ranked;
use crate::common::{
    Asleep, AtStage, Clickable, Flies, Gripping, LANTERN_COLOUR, LightSource, Occupied, Sneaks,
    StaffMark, TokenGlow, VoidSkin,
};

pub(super) fn mark(commands: &mut Commands, token: Entity, look: &EntityLook) {
    let token = &mut commands.entity(token);
    token.insert(AtStage(look.stage));
    let mark = look.mark.as_ref();
    set(token, mark.map(|mark| StaffMark(mark.shown().to_owned())));
    // A burning lantern: others see by it too.
    let lit = look.light > shared::dungeon::CARRIED_LIGHT;
    set(
        token,
        lit.then_some(LightSource {
            radius: look.light,
            colour: LANTERN_COLOUR,
            darkvision: 0,
        }),
    );
    set(token, look.sneaking.then_some(Sneaks));
    set(token, look.flight.map(Flies));
    set(token, look.asleep.then_some(Asleep));
    set(token, look.gripping.then_some(Gripping));
    // The inn's folk: a click or tap talks to them (`talk`).
    let title = look.title.as_ref();
    set(token, title.map(|title| Occupied(title.occupation)));
    set(token, title.map(|_| Clickable));
    set(token, look.void.then_some(VoidSkin));
    set(token, look.rank.map(Ranked));
    set(token, look.boss.clone().map(SeenBoss));
    if look.boss.is_none() {
        token.remove::<TokenGlow>();
    }
}

/// Puts this on, or takes off what was there.
fn set<C: Component>(token: &mut EntityCommands, held: Option<C>) {
    match held {
        Some(held) => token.insert(held),
        None => token.remove::<C>(),
    };
}
