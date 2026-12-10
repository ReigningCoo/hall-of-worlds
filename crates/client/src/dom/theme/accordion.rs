//! Accordions (`details`, `summary`): rows close under one another. The
//! summary's raised box (`build/details.rs`) takes the buttons' colours as it
//! is pointed at and pressed (`widgets`); the row round it is the panel's
//! parchment, so a row stuck at the top of a scroll area hides what scrolls
//! under its gutter and indent.

use bevy::prelude::*;

use super::{Look, Theme};
use crate::dom::tag::Tag;
use crate::widgets::PARCHMENT;

/// Between a summary and the rows under it, and between a summary's gutter,
/// indent and raised box.
const CLOSE: f32 = 4.0;
const ALONG: f32 = 8.0;

pub(super) fn add(theme: &mut Theme) {
    let details = Look {
        gap: CLOSE,
        ..default()
    };
    theme.set(Tag::Details, "", details);
    let [red, green, blue] = PARCHMENT;
    let summary = Look {
        gap: ALONG,
        background: Some(Color::srgb_u8(red, green, blue)),
        ..default()
    };
    theme.set(Tag::Summary, "", summary);
}
