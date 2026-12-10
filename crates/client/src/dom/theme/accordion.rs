//! Accordions (`details`, `summary`): rows raised like buttons, close under
//! one another. The summary's colours as it is pointed at and pressed are
//! the buttons' (`widgets`), from this background.

use bevy::prelude::*;

use super::{Look, Theme};
use crate::dom::tag::Tag;
use crate::widgets::RAISED_BACKGROUND;

/// Between a summary and the rows under it, and between what is in a summary.
const CLOSE: f32 = 4.0;
const ALONG: f32 = 8.0;

pub(super) fn add(theme: &mut Theme) {
    let details = Look {
        gap: CLOSE,
        ..default()
    };
    theme.set(Tag::Details, "", details);
    let summary = Look {
        gap: ALONG,
        background: Some(RAISED_BACKGROUND),
        ..default()
    };
    theme.set(Tag::Summary, "", summary);
}
