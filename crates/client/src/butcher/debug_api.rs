//! `client.corpses`: the corpses on the level as the client knows them and
//! the Butcher panel's rows; `kill: <mob id>` kills a mob (a debug tool, for
//! making a corpse), `click: <corpse id>` acts as a click or tap on a corpse
//! and `take: <slot>` as Take on the open panel's part. See
//! `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};
use shared::id::Id;
use shared::protocol::{ButcherAsk, ClientMessage};

use super::corpses::{Corpse, Corpses};
use super::open::CorpseClicked;
use super::panel::ButcherPanel;
use crate::common::Lying;
use crate::connection::ToServer;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.corpses", corpses);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct CorpsesParams {
    kill: Option<Id>,
    click: Option<Id>,
    take: Option<u8>,
}

fn corpses(
    In(request): In<Option<Value>>,
    (told, panel): (Res<Corpses>, Res<ButcherPanel>),
    lying: Query<Option<&Lying>, With<Corpse>>,
    mut clicked: MessageWriter<CorpseClicked>,
    mut to_server: MessageWriter<ToServer>,
) -> BrpResult {
    let asked: CorpsesParams = params(request)?;
    if let Some(mob) = asked.kill {
        to_server.write(ToServer(ClientMessage::DevKillMob { mob }));
    }
    if let Some(id) = asked.click {
        told.get(id)
            .ok_or_else(|| refused(format!("No corpse {id:?}")))?;
        clicked.write(CorpseClicked(id));
    }
    if let Some(slot) = asked.take {
        let open = panel.0.as_ref().ok_or_else(|| refused("No panel open"))?;
        let ask = ButcherAsk::Take {
            corpse: open.corpse,
            slot,
        };
        to_server.write(ToServer(ClientMessage::Butcher(ask)));
    }
    let list: Vec<Value> = (told.0.values())
        .map(|(entity, look)| {
            let lying = lying.get(*entity).ok().flatten();
            json!({
                "id": look.id,
                "kind": format!("{:?}", look.kind),
                "at": [look.at.x, look.at.y],
                "cell": look.at.cell(),
                "lying": lying.is_some(),
                "fell": lying.and_then(|lying| lying.fell).is_some(),
                "loot": look.loot,
                "parts": look.parts,
            })
        })
        .collect();
    let open = panel.0.as_ref().map(|open| {
        let parts: Vec<Value> = (open.shown.iter().flatten())
            .map(|part| {
                json!({
                    "slot": part.slot,
                    "name": part.name,
                    "grams": part.grams,
                    "taking": format!("{:?}", part.taking),
                })
            })
            .collect();
        json!({ "corpse": open.corpse, "parts": parts })
    });
    Ok(json!({ "corpses": list, "panel": open }))
}
