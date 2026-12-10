//! Accordions at work (`details` and `summary`): a press anywhere on a
//! summary opens or closes its details, closing its open siblings of the
//! same `name`, and keeps the summary where it was on screen; what shows
//! follows `open`, whoever set it (a press, or code through `Dom`). The
//! building is `build/details.rs`.

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

use super::controls::{UiEvent, UiValue};
use super::input::Click;
use super::parts::{Control, ControlOf, Element};
use crate::widgets::{ButtonPressed, ScrollAnchor, Sticky, UiId, logical_rect};

/// How much further in each level of rows goes, unless `indent` says.
pub(super) const INDENT: f32 = 16.0;

/// On a `details`: how far in the summaries of the rows inside it go.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Indent(pub f32);

/// On a `details`: its summary, what shows only while open, and the chevron
/// (none when nothing is inside: it never opens).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct DetailsParts {
    pub summary: Entity,
    pub body: Entity,
    pub chevron: Option<Entity>,
}

/// On a `summary`: the `details` it opens. The debug API presses it as a
/// button.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct SummaryOf(pub Entity);

pub(super) fn add(app: &mut App) {
    app.add_observer(press_summary).add_systems(
        PostUpdate,
        (
            toggle_details.before(super::BuildDocuments),
            show_open
                .after(super::BuildDocuments)
                .before(bevy::ui::UiSystems::Layout),
        ),
    );
}

/// How far in the rows inside a details go: as far as its own summary, and
/// its `indent` (or `INDENT`) more.
pub(super) fn inner_indent(outer: f32, own: Option<f32>) -> f32 {
    outer + own.unwrap_or(INDENT)
}

/// Which of the details beside one opening (each its entity, `name` and
/// whether it is open) close: the open ones with the same name, if it has one.
pub(super) fn closed_by<'a>(
    opening: Entity,
    name: Option<&str>,
    beside: impl IntoIterator<Item = (Entity, Option<&'a str>, bool)>,
) -> Vec<Entity> {
    let Some(name) = name else {
        return Vec::new();
    };
    let shut = beside
        .into_iter()
        .filter(|&(other, other_name, open)| other != opening && open && other_name == Some(name));
    shut.map(|(other, ..)| other).collect()
}

/// A control, or a part of one.
type AnyControl = Or<(With<Control>, With<ControlOf>)>;

/// A click anywhere on a summary presses it, as a button is pressed (so the
/// debug API's press does the same), but one on a control in it (a box in its
/// gutter), which does its own work.
fn press_summary(
    click: On<Click>,
    summaries: Query<(), With<SummaryOf>>,
    controls: Query<(), AnyControl>,
    parents: Query<&ChildOf>,
    mut pressed: MessageWriter<ButtonPressed>,
) {
    let summary = click.entity;
    if !summaries.contains(summary) {
        return;
    }
    let from = click.original_event_target();
    let mut between = std::iter::once(from)
        .chain(parents.iter_ancestors(from))
        .take_while(|&up| up != summary);
    if !between.any(|up| controls.contains(up)) {
        pressed.write(ButtonPressed(summary));
    }
}

/// Opens or closes the details of each summary pressed, closing its open
/// siblings of the same name, and tells each change by the details' id.
#[allow(clippy::type_complexity)]
fn toggle_details(
    mut commands: Commands,
    mut pressed: MessageReader<ButtonPressed>,
    summaries: Query<(&SummaryOf, &ComputedNode, &UiGlobalTransform)>,
    mut details: Query<(Entity, &mut Element, &DetailsParts, &ChildOf, Option<&UiId>)>,
    mut events: MessageWriter<UiEvent>,
) {
    for &ButtonPressed(summary) in pressed.read() {
        let Ok((&SummaryOf(of), node, global)) = summaries.get(summary) else {
            continue;
        };
        let Ok((_, element, parts, holder, _)) = details.get(of) else {
            continue;
        };
        if parts.chevron.is_none() {
            continue;
        }
        let open = !element.attrs.has("open");
        let mut changes = vec![(of, open)];
        if open {
            let (name, holder) = (element.attrs.text("name"), holder.parent());
            let beside = details.iter().filter(|(.., up, _)| up.parent() == holder);
            let beside = beside.map(|(other, element, ..)| {
                (other, element.attrs.text("name"), element.attrs.has("open"))
            });
            let shut = closed_by(of, name, beside);
            changes.extend(shut.into_iter().map(|other| (other, false)));
        }
        for (entity, open) in changes {
            let Ok((_, mut element, _, _, id)) = details.get_mut(entity) else {
                continue;
            };
            element.attrs.set_flag("open", open);
            if let Some(id) = id {
                let value = UiValue::Flag(open);
                events.write(UiEvent { id: *id, value });
            }
        }
        let top = logical_rect(node, global).0.y;
        commands.entity(summary).try_insert(ScrollAnchor { top });
    }
}

/// Shows or hides what is inside each details as `open` says, turns its
/// chevron, and has an open one's summary stick in a scroll area.
fn show_open(
    mut commands: Commands,
    changed: Query<(Entity, &Element, &DetailsParts), Changed<Element>>,
    mut nodes: Query<&mut Node>,
    mut turned: Query<&mut UiTransform>,
) {
    for (entity, element, parts) in &changed {
        let open = element.attrs.has("open") && parts.chevron.is_some();
        let display = if open { Display::Flex } else { Display::None };
        if let Ok(mut body) = nodes.get_mut(parts.body)
            && body.display != display
        {
            body.display = display;
        }
        if let Some(chevron) = parts.chevron
            && let Ok(mut turn) = turned.get_mut(chevron)
        {
            turn.rotation = chevron_turn(open);
        }
        let mut summary = commands.entity(parts.summary);
        match open {
            true => summary.try_insert(Sticky { within: entity }),
            false => summary.try_remove::<Sticky>(),
        };
    }
}

/// A chevron points down while its row is open, and to the right while shut.
pub(super) fn chevron_turn(open: bool) -> Rot2 {
    match open {
        true => Rot2::IDENTITY,
        false => Rot2::degrees(-90.0),
    }
}

#[cfg(test)]
mod click_tests;
#[cfg(test)]
mod tests;
