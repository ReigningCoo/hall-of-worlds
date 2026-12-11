//! The chat panel and its button, as markup: a black box at the bottom left,
//! above the Character, Quest Log, Trade and Chat buttons, with its tabs, a
//! close button (and one closing the chosen conversation), the log and the box
//! to type in; and the Chat button right of the Trade button, which brings the
//! panel back.

use bevy::prelude::*;

use super::icon::chat_icon;
use crate::common::GameView;
use crate::dom::{Pictures, Template, bottom_strip, document};
use crate::html;
use crate::widgets::{ButtonTooltip, StickToBottom, TextBox, UiId};

/// 8 from the window's left, 8 above the buttons (8 from the bottom, 34 tall):
/// narrow enough to leave the action bar clear.
pub(super) static PANEL: Template = html!(
    "chat.panel",
    r#"
<div id="panel" form="chat" class="chat" left="8" bottom="50" width="400" height="240" hidden>
  <div margin="4" fills>
    <span nowrap>
      <tab-bar id="tabs" form="chat" fills>
        <option value="0">Global</option>
      </tab-bar>
      <button id="close_tab" form="chat" class="small" title="Close This Conversation" hidden>-</button>
      <button id="close" form="chat" class="small" title="Close Chat">x</button>
    </span>
    <scroll id="log" form="chat" fills>
      <canvas id="lines" form="chat"/>
    </scroll>
    <div>
      <input id="say" form="chat" type="text" maxlength="256" placeholder="Enter to chat, / for a command"/>
    </div>
  </div>
</div>
"#
);

/// 6 right of the Trade button (88 from the left, 34 across), as the others.
pub(super) static BUTTON: Template = html!(
    "chat.button",
    r#"
<button id="chat" form="hud" left="128" bottom="8" width="34" height="34">
  <img src="picture:chat"/>
</button>
"#
);

/// The parts code finds.
#[derive(Component)]
pub(super) struct ChatButton;
#[derive(Component)]
pub(super) struct SayBox;
#[derive(Component)]
pub(super) struct LinesCanvas;

pub(super) fn spawn_chat(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut pictures: ResMut<Pictures>,
) {
    pictures.name("chat", images.add(chat_icon()));
    // Above the maps, as the other corner buttons are.
    let button = (document(&BUTTON), GlobalZIndex(15));
    commands.spawn(button).insert(bottom_strip());
    let panel = (document(&PANEL), GlobalZIndex(14));
    commands.spawn(panel).insert(bottom_strip());
}

/// Marks the parts once built: the button with its tip, the box reading its
/// own Return, Esc and arrows, the log keeping to its bottom.
pub(super) fn bind_parts(new: Query<(Entity, &UiId), Added<UiId>>, mut commands: Commands) {
    for (entity, id) in &new {
        let mut bound = commands.entity(entity);
        match id.parts() {
            ("hud", "chat") => {
                bound.insert((ChatButton, ButtonTooltip("Chat".into())));
            }
            ("chat", "say") => {
                let mut text_box = bound.entry::<TextBox>();
                text_box.and_modify(|mut text_box| text_box.takes_keys = false);
                bound.insert(SayBox);
            }
            ("chat", "log") => {
                bound.insert(StickToBottom);
            }
            ("chat", "lines") => {
                // One line under another, across the log.
                let mut node = bound.entry::<Node>();
                node.and_modify(|mut node| {
                    node.flex_direction = FlexDirection::Column;
                    node.width = Val::Percent(100.0);
                });
                bound.insert(LinesCanvas);
            }
            _ => {}
        }
    }
}

/// The button is hidden while connecting.
pub(super) fn show_button(
    view: Res<State<GameView>>,
    button: Option<Single<&mut Visibility, With<ChatButton>>>,
) {
    let Some(mut button) = button else {
        return;
    };
    button.set_if_neq(if *view.get() == GameView::Connecting {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    });
}
