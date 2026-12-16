//! Someone's companion seen (companions plan PR 3): marked with whose it is
//! (`common::Companioned`), and laid down while knocked out
//! (`common::KnockedOut`), collapsing if it was seen standing.

use bevy::prelude::*;
use shared::mob::EntityLook;

use crate::common::{Companioned, KnockedOut};

/// Marks `spawned`, the token just made for `look`, if it is a companion.
/// `was_out` is whether its last token showed it knocked out (`None` if it
/// had none); `now` the app's time.
pub(super) fn mark(
    commands: &mut Commands,
    spawned: Entity,
    look: &EntityLook,
    was_out: Option<bool>,
    now: f32,
) {
    let Some(companion) = &look.companion else {
        return;
    };
    let mut token = commands.entity(spawned);
    let name = look.name.clone().unwrap_or_default();
    let companion = companion.clone();
    token.insert(Companioned { name, companion });
    if look.companion.as_ref().is_some_and(|c| c.out) {
        let fell = (was_out == Some(false)).then_some(now);
        token.insert(KnockedOut { fell });
    }
}
