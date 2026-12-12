//! The box's own keys while it has the keyboard, read before the system menu
//! and the game see them, as the debug menu's search does: Return sends the
//! line (and gives the keyboard back if Enter or `/` gave it), Esc gives it
//! back, Up and Down step through the lines sent, Tab completes (`suggest`);
//! and nothing else gets any keys meanwhile. A press anywhere else gives the
//! keyboard back too.

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use shared::protocol::ClientMessage;

use super::candidates::{invited_names, member_names, partner_names, player_names};
use super::complete::Names;
use super::markup::SayBox;
use super::send::{Typed, typed};
use super::state::Chat;
use super::suggest::{Outcome, drop_suggestion, suggest};
use crate::common::{
    HoverName, OpenGroupPanel, OpenTradeWith, Other, OwnGroup, TradePartners, Wording, unix_now,
};
use crate::connection::ToServer;
use crate::dom::Hit;
use crate::widgets::{SoftKey, SoftKeyPressed, TextBox, TextCursor, TextFocus};

#[allow(clippy::too_many_arguments)]
pub(super) fn read_keys(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    hit: Res<Hit>,
    mut soft_keys: MessageReader<SoftKeyPressed>,
    mut focus: ResMut<TextFocus>,
    mut boxes: Query<(Entity, &mut TextBox, &TextCursor), With<SayBox>>,
    (mut chat, wording): (ResMut<Chat>, Res<Wording>),
    (partners, group, others): (
        Res<TradePartners>,
        Res<OwnGroup>,
        Query<(&Other, &HoverName)>,
    ),
    (mut to_server, mut trade): (MessageWriter<ToServer>, MessageWriter<OpenTradeWith>),
    mut group_panel: MessageWriter<OpenGroupPanel>,
    (mut typed_keys, mut shift): (MessageReader<KeyboardInput>, Local<bool>),
) {
    // Followed from the key events: the pressed keys are cleared each frame
    // while the box has the keyboard, so a Shift held since isn't in them.
    for key in typed_keys.read() {
        if matches!(key.key_code, KeyCode::ShiftLeft | KeyCode::ShiftRight) {
            *shift = key.state == ButtonState::Pressed;
        }
    }
    let soft: Vec<SoftKey> = soft_keys.read().map(|key| key.0).collect();
    let Ok((entity, mut text_box, cursor)) = boxes.single_mut() else {
        return;
    };
    if focus.0 != Some(entity) {
        drop_suggestion(&mut text_box, &mut chat);
        return;
    }
    let at_end = cursor.at_end(&text_box);
    let seen = (others.iter()).filter(|(other, _)| other.player);
    let players = player_names(&chat, seen.map(|(_, name)| name.0.as_str()));
    let trade_partners = partner_names(&partners);
    let (members, invited) = (member_names(&group), invited_names(&group));
    let names = || Names {
        players: &players,
        partners: &trade_partners,
        members: &members,
        invited: &invited,
    };
    if suggest(&keys, *shift, &mut chat, &mut text_box, at_end, names) == Outcome::Done {
        keys.reset_all();
        return;
    }
    let pressed_elsewhere = mouse.just_pressed(MouseButton::Left) && !hit.chain.contains(&entity);
    let send = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
        || soft.contains(&SoftKey::Return);
    let escape = keys.just_pressed(KeyCode::Escape) || soft.contains(&SoftKey::Escape);
    if send {
        let line = std::mem::take(&mut text_box.text);
        match typed(
            &line,
            &mut chat,
            &wording.0,
            unix_now(),
            (&partners, &group),
        ) {
            Typed::Ask(ask) => _ = to_server.write(ToServer(ClientMessage::Chat(ask))),
            Typed::Trade(with) => _ = trade.write(OpenTradeWith(with)),
            Typed::Group(ask) => _ = to_server.write(ToServer(ClientMessage::Group(ask))),
            Typed::GroupPanel => _ = group_panel.write(OpenGroupPanel),
            Typed::Nothing => {}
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
