//! Disarm Trap and Set Trap used (`abilities`' `UseTrapAbility`): Disarm
//! Trap asks at once for a known trap in reach, else starts choosing one on
//! the map; Set Trap opens or closes its panel (`set_panel/`). Used again
//! while choosing, either stops.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::protocol::ClientMessage;
use shared::trap::TrapAsk;

use super::asks::UseTrapAbility;
use super::choosing::Choosing;
use super::disarm::{REACH, nearest};
use super::known::KnownTraps;
use super::set_panel::SetPanel;
use crate::common::MapPosition;
use crate::connection::ToServer;
use crate::player::Player;

pub(super) fn use_trap_abilities(
    mut used: MessageReader<UseTrapAbility>,
    (mut choosing, mut panel): (ResMut<Choosing>, ResMut<SetPanel>),
    known: Res<KnownTraps>,
    player: Single<&MapPosition, With<Player>>,
    mut to_server: MessageWriter<ToServer>,
) {
    for &UseTrapAbility(ability) in used.read() {
        match (ability, *choosing) {
            (Ability::DisarmTrap, Choosing::Disarm) | (Ability::SetTrap, Choosing::Set { .. }) => {
                *choosing = Choosing::Off;
            }
            (Ability::DisarmTrap, _) => match nearest(&known.0, (player.x, player.y), REACH) {
                Some(trap) => {
                    *choosing = Choosing::Off;
                    let ask = TrapAsk::Disarm { trap };
                    to_server.write(ToServer(ClientMessage::Trap(ask)));
                }
                None => *choosing = Choosing::Disarm,
            },
            (Ability::SetTrap, _) => {
                *choosing = Choosing::Off;
                panel.open = !panel.open;
            }
            _ => {}
        }
    }
}
