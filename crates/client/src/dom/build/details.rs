//! `details` and `summary`: an accordion row. The summary is a row across the
//! whole width: what in it is marked `gutter` in a column at the far left,
//! then the indent (deeper rows further in), then a box raised like a button
//! reaching the right edge, holding the rest of it and a chevron at its far
//! right if there is anything to open. So each level's box starts further in.
//! What follows the summary goes in a body under it, shown while `open`
//! (`details::show_open`).

use bevy::prelude::*;

use super::{Builder, Inside};
use crate::dom::check::{Checked, CheckedNode};
use crate::dom::details::{DetailsParts, Indent, SummaryOf, chevron_turn, inner_indent};
use crate::widgets::{BUTTON_BORDER, ButtonState, RAISED_BACKGROUND};

/// Between one row and the next.
const BODY_GAP: f32 = 4.0;
/// The chevron's box, and its two strokes: length, left, top, turn.
const CHEVRON: f32 = 12.0;
const STROKES: [(f32, f32, f32, f32); 2] = [(8.0, -1.0, 5.0, 45.0), (8.0, 4.0, 5.0, -45.0)];
const STROKE: f32 = 2.0;
/// Inside the raised box, at its ends (and half that above and below), and
/// between what is in it.
const BOX_PADDING: f32 = 8.0;
const BOX_GAP: f32 = 8.0;

impl Builder<'_, '_, '_> {
    /// Fills a details' element: its summary row, then the body.
    pub(super) fn details(&mut self, entity: Entity, element: &Checked, inside: Inside) {
        // (Checked: the summary comes first.)
        let mut children = element.children.iter();
        let Some(CheckedNode::Element(summary)) = children.next() else {
            return;
        };
        let body: Vec<CheckedNode> = children.cloned().collect();
        let open = element.attrs.has("open");
        let row = self.summary(entity, summary, inside, !body.is_empty(), open);
        let chevron = row.1;
        let display = match open && chevron.is_some() {
            true => Display::Flex,
            false => Display::None,
        };
        let node = Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(BODY_GAP),
            display,
            ..default()
        };
        let holder = self.commands.spawn((node, ChildOf(entity))).id();
        let indent = inner_indent(inside.indent, element.attrs.number("indent"));
        self.nodes(holder, &body, Inside { indent, ..inside });
        let parts = DetailsParts {
            summary: row.0,
            body: holder,
            chevron,
        };
        self.commands.entity(entity).insert((parts, Indent(indent)));
    }

    /// The summary's row, and its chevron if it opens anything.
    fn summary(
        &mut self,
        details: Entity,
        summary: &Checked,
        inside: Inside,
        opens: bool,
        open: bool,
    ) -> (Entity, Option<Entity>) {
        let (row, within) = self.shell(details, summary, inside);
        let in_gutter =
            |node: &CheckedNode| matches!(node, CheckedNode::Element(it) if it.attrs.has("gutter"));
        let (gutter, rest): (Vec<CheckedNode>, Vec<CheckedNode>) =
            summary.children.iter().cloned().partition(in_gutter);
        if !gutter.is_empty() {
            let column = Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            };
            let column = self.commands.spawn((column, ChildOf(row))).id();
            self.nodes(column, &gutter, within);
        }
        if inside.indent > 0.0 {
            let room = Node {
                width: px(inside.indent),
                flex_shrink: 0.0,
                ..default()
            };
            self.commands.spawn((room, ChildOf(row)));
        }
        let line = within.style.size.pixels() * self.theme.line;
        let raised = self.commands.spawn((raised_box(line), ChildOf(row))).id();
        self.nodes(raised, &rest, within);
        let chevron = opens.then(|| self.chevron(raised, within.style.colour, open));
        // Raised like a button, lit when pointed at, with a ripple when pressed.
        let look = (
            ButtonState::Normal,
            BackgroundColor(RAISED_BACKGROUND),
            BorderColor::default(),
        );
        self.commands.entity(raised).insert(look);
        self.commands.entity(row).insert(SummaryOf(details));
        (row, chevron)
    }

    /// A chevron at the far right of a summary, turned as `open` is.
    fn chevron(&mut self, row: Entity, colour: Color, open: bool) -> Entity {
        let node = Node {
            width: px(CHEVRON),
            height: px(CHEVRON),
            margin: UiRect::left(Val::Auto),
            flex_shrink: 0.0,
            ..default()
        };
        let turn = UiTransform::from_rotation(chevron_turn(open));
        let chevron = self.commands.spawn((node, turn, ChildOf(row))).id();
        for (length, left, top, degrees) in STROKES {
            let stroke = Node {
                position_type: PositionType::Absolute,
                left: px(left),
                top: px(top),
                width: px(length),
                height: px(STROKE),
                ..default()
            };
            let turn = UiTransform::from_rotation(Rot2::degrees(degrees));
            let line = (stroke, turn, BackgroundColor(colour));
            self.commands.spawn((line, ChildOf(chevron)));
        }
        chevron
    }
}

/// The summary's raised box: from the indent to the right edge, edged like a
/// button, at least a line of writing tall.
fn raised_box(line: f32) -> Node {
    Node {
        flex_grow: 1.0,
        min_width: px(0),
        align_items: AlignItems::Center,
        column_gap: px(BOX_GAP),
        border: UiRect::all(px(BUTTON_BORDER)),
        padding: UiRect::axes(px(BOX_PADDING), px(BOX_PADDING / 2.0)),
        min_height: px(line + BOX_PADDING),
        ..default()
    }
}
