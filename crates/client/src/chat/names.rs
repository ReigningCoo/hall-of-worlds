//! A click or tap on someone's name in a line opens the conversation with
//! them: the spans under the pointer are found from the text's laid-out runs,
//! each of which names its span, and so its `StyledRun`.

use bevy::prelude::*;
use bevy::text::{ComputedTextBlock, TextLayoutInfo};
use bevy::ui::UiGlobalTransform;

use super::state::Chat;
use crate::dom::Click;
use crate::widgets::{StyledRun, TextFocus};

/// On a line with someone else's name: whose, and which run it is.
#[derive(Component)]
pub(super) struct LineName {
    pub name: String,
    pub run: usize,
}

pub(super) fn click_name(
    click: On<Click>,
    lines: Query<(
        &LineName,
        &TextLayoutInfo,
        &ComputedTextBlock,
        &ComputedNode,
        &UiGlobalTransform,
    )>,
    runs: Query<&StyledRun>,
    mut chat: ResMut<Chat>,
    mut focus: ResMut<TextFocus>,
    boxes: Query<Entity, With<super::markup::SayBox>>,
) {
    let Ok((line, layout, block, node, place)) = lines.get(click.entity) else {
        return;
    };
    // From interface pixels to the text's own physical ones, from its corner.
    let corner = place.translation - node.size() / 2.0;
    let at = click.at / node.inverse_scale_factor() - corner;
    let on_name = layout.run_geometry.iter().any(|run| {
        let span = block.entities().get(run.section_index as usize);
        let named = span.and_then(|span| runs.get(span.entity).ok());
        named.is_some_and(|named| named.0 == line.run) && run.bounds.contains(at)
    });
    if !on_name {
        return;
    }
    let tab = chat.tell_tab(&line.name);
    chat.choose(tab);
    // Ready to answer them.
    focus.0 = boxes.iter().next();
}
