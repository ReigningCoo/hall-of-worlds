//! The box's own keys while it has the keyboard, read before the system menu
//! and the game see them, as the debug menu's search does: Return sends the
//! line (and gives the keyboard back if Enter or `/` gave it), Esc gives it
//! back, Up and Down step through the lines sent; and nothing else gets any
//! keys meanwhile. A press anywhere else gives the keyboard back too.

use bevy::prelude::*;
use shared::protocol::ClientMessage;

use super::markup::SayBox;
use super::send::typed;
use super::state::Chat;
use crate::common::{Wording, unix_now};
use crate::connection::ToServer;
use crate::dom::Hit;
use crate::widgets::{SoftKey, SoftKeyPressed, TextBox, TextFocus};

#[allow(clippy::too_many_arguments)]
pub(super) fn read_keys(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    hit: Res<Hit>,
    mut soft_keys: MessageReader<SoftKeyPressed>,
    mut focus: ResMut<TextFocus>,
    mut boxes: Query<(Entity, &mut TextBox), With<SayBox>>,
    (mut chat, wording): (ResMut<Chat>, Res<Wording>),
    mut to_server: MessageWriter<ToServer>,
) {
    let soft: Vec<SoftKey> = soft_keys.read().map(|key| key.0).collect();
    let Ok((entity, mut text_box)) = boxes.single_mut() else {
        return;
    };
    if focus.0 != Some(entity) {
        return;
    }
    let pressed_elsewhere = mouse.just_pressed(MouseButton::Left) && !hit.chain.contains(&entity);
    let send = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
        || soft.contains(&SoftKey::Return);
    let escape = keys.just_pressed(KeyCode::Escape) || soft.contains(&SoftKey::Escape);
    if send {
        let line = std::mem::take(&mut text_box.text);
        if let Some(ask) = typed(&line, &mut chat, &wording.0, unix_now()) {
            to_server.write(ToServer(ClientMessage::Chat(ask)));
        }
    } else if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::ArrowDown) {
        let back = keys.just_pressed(KeyCode::ArrowUp);
        if let Some(line) = chat.step(back) {
            text_box.text = line;
        }
    }
    if escape || pressed_elsewhere || (send && chat.by_key) {
        focus.0 = None;
        chat.by_key = false;
    }
    keys.reset_all();
}
