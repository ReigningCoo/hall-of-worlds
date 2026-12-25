//! Keeping a dropdown's words and arrow up to date.

use bevy::prelude::*;

use super::super::{BUTTON_BORDER, ButtonState, INK, Pressable, spawn_button};
use super::{
    Dropdown, FONT, GAP, ListOption, ListRows, OpenList, ROW, ROW_ICON, drawn_now, label_of,
};

/// Keeps a dropdown's words or picture and an open list's rows up to date.
pub(in crate::widgets) fn show_dropdowns(
    mut commands: Commands,
    mut open: ResMut<OpenList>,
    changed: Query<(Entity, &Dropdown, &Children), Changed<Dropdown>>,
    dropdowns: Query<&Dropdown>,
    mut labels: Query<&mut Text>,
    mut pictures: Query<&mut ImageNode>,
    rows: Query<Entity, With<ListRows>>,
) {
    for (entity, dropdown, children) in &changed {
        let icon = dropdown.icons.get(dropdown.selected);
        let mut pictured = false;
        for &child in children {
            if let Ok(mut text) = labels.get_mut(child) {
                text.0 = label_of(dropdown);
            }
            if let Ok(mut picture) = pictures.get_mut(child) {
                pictured = true;
                if let Some(icon) = icon
                    && picture.image != *icon
                {
                    picture.image = icon.clone();
                }
            }
        }
        // A dropdown with words given pictures shows the chosen one's too.
        if let (false, Some(icon)) = (pictured, icon) {
            let picture = commands
                .spawn((ImageNode::new(icon.clone()), picture_node()))
                .id();
            commands.entity(entity).insert_children(0, &[picture]);
        }
    }
    let Some(list) = &mut open.0 else {
        return;
    };
    let (Ok(dropdown), Ok(holder)) = (dropdowns.get(list.dropdown), rows.single()) else {
        return;
    };
    let now = drawn_now(dropdown, list);
    if list.drawn.as_ref() == Some(&now) {
        return;
    }
    commands.entity(holder).despawn_children();
    commands.entity(holder).with_children(|holder| {
        if now.count == 0 {
            holder.spawn((Text::new("No matches"), FONT.font(), TextColor(INK)));
        }
        for row in &now.rows {
            let state = match (row.greyed, row.highlighted) {
                (true, _) => ButtonState::Disabled,
                (false, true) => ButtonState::Selected,
                (false, false) => ButtonState::Normal,
            };
            let node = Node {
                height: px(ROW),
                ..default()
            };
            let mut button = spawn_button(holder, state, row.words.clone(), FONT, node);
            button.insert((ListOption(row.at), Pressable));
            if let Some(icon) = &row.icon {
                with_icon(&mut button, icon.clone());
            }
        }
        if now.count > list.rows {
            let (first, last) = (now.first + 1, now.first + now.rows.len());
            holder.spawn((
                Text::new(format!("{first} to {last} of {}", now.count)),
                FONT.font(),
                TextLayout::justify(Justify::Center),
                TextColor(INK),
            ));
        }
    });
    list.drawn = Some(now);
}

/// Puts a picture before an option's words, and both at its left.
fn with_icon(button: &mut EntityCommands, icon: Handle<Image>) {
    button.insert(Node {
        height: px(ROW),
        border: UiRect::all(px(BUTTON_BORDER)),
        padding: UiRect::horizontal(px(GAP * 2.0)),
        column_gap: px(GAP * 2.0),
        align_items: AlignItems::Center,
        ..default()
    });
    let picture = button
        .commands()
        .spawn((ImageNode::new(icon), picture_node()))
        .id();
    button.insert_children(0, &[picture]);
}

/// An option's picture: a line high, as wide as its shape (square for an
/// icon, long for a planet's runes).
fn picture_node() -> Node {
    Node {
        height: px(ROW_ICON),
        flex_shrink: 0.0,
        margin: UiRect::right(px(GAP)),
        ..default()
    }
}
