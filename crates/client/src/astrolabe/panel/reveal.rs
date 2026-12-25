//! Where the panel is taller than the window has room for: scrolled down to
//! the planets or runes to choose from as they are shown.

use bevy::prelude::*;

use super::state::{More, Panel};
use crate::widgets::UiId;

/// How many frames what is new takes to be laid out, at most.
const FRAMES: u8 = 4;

/// What was shown last, and for how many frames more to follow the end.
#[derive(Default)]
pub(super) struct Following {
    more: More,
    frames: u8,
}

pub(super) fn reveal(
    panel: Res<Panel>,
    mut following: Local<Following>,
    mut areas: Query<(&UiId, &ComputedNode, &mut ScrollPosition)>,
) {
    let more = panel.0.as_ref().map(|open| open.more).unwrap_or_default();
    if more != following.more {
        following.more = more;
        following.frames = if more == More::Nothing { 0 } else { FRAMES };
    }
    if following.frames == 0 {
        return;
    }
    following.frames -= 1;
    let all = (areas.iter_mut()).find(|(id, ..)| id.parts() == ("astrolabe", "all"));
    if let Some((_, node, mut at)) = all {
        let hidden = (node.content_size().y - node.size().y).max(0.0);
        at.y = hidden * node.inverse_scale_factor();
    }
}
