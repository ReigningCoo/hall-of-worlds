//! `client.inn_folk`: the inn's folk in sight (id, occupation, name, cell)
//! and the inn panels open (whom, Garrick's offer, a quest just handed in);
//! `click: <mob id>` acts as a click or tap on one of them. See
//! `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};
use shared::id::Id;

use super::open::FolkClicked;
use super::state::InnTalks;
use crate::common::{HoverName, Occupied, Other, SpotPosition};

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.inn_folk", inn_folk);
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct FolkParams {
    click: Option<Id>,
}

fn inn_folk(
    In(request): In<Option<Value>>,
    folk: Query<(&Other, &Occupied, &SpotPosition, &HoverName)>,
    open: Res<InnTalks>,
    mut clicked: MessageWriter<FolkClicked>,
) -> BrpResult {
    let asked: FolkParams = params(request)?;
    if let Some(id) = asked.click {
        if !folk.iter().any(|(other, ..)| other.id == id) {
            return Err(refused(format!("No one of the folk {id:?} in sight")));
        }
        clicked.write(FolkClicked(id));
    }
    let list: Vec<Value> = (folk.iter())
        .map(|(other, occupied, at, name)| {
            json!({
                "id": other.id,
                "occupation": format!("{:?}", occupied.0),
                "name": name.0,
                "cell": at.0.cell(),
            })
        })
        .collect();
    let panels: Vec<Value> = (open.0.iter())
        .map(|talk| {
            json!({
                "mob": talk.mob,
                "occupation": format!("{:?}", talk.occupation),
                "offer": talk.offer.map(|offer| format!("{offer:?}")),
                "ended": talk.ended.map(|quest| format!("{quest:?}")),
                "refused": talk.refused,
            })
        })
        .collect();
    Ok(json!({ "folk": list, "panels": panels }))
}
