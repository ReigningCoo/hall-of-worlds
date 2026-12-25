//! Someone's companion seen (companions plan PR 3): marked with whose it is
//! (`common::Companioned`), and laid down while knocked out
//! (`common::KnockedOut`), collapsing if it was seen standing.

use bevy::prelude::*;
use shared::mob::EntityLook;

use crate::common::{Companioned, KnockedOut, Lying};

/// Marks `token` as `look`'s, if it is a companion, and stands it up again
/// if it isn't out. `was_out` is whether it was last seen knocked out
/// (`None` if not seen before); `now` the app's time.
pub(super) fn mark(
    commands: &mut Commands,
    token: Entity,
    look: &EntityLook,
    was_out: Option<bool>,
    now: f32,
) {
    let mut token = commands.entity(token);
    let out = look.companion.as_ref().is_some_and(|c| c.out);
    if !out {
        token.remove::<(KnockedOut, Lying)>();
    } else if was_out != Some(true) {
        let fell = (was_out == Some(false)).then_some(now);
        token.insert(KnockedOut { fell });
    }
    match &look.companion {
        Some(companion) => {
            let name = look.name.clone().unwrap_or_default();
            let companion = companion.clone();
            token.insert(Companioned { name, companion });
        }
        None => {
            token.remove::<Companioned>();
        }
    }
}
