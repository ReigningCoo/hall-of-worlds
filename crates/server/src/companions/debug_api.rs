//! `server.companion`: a player's companions (as saved, and their mobs), and
//! giving one or knocking one out, for testing (companions plan PR 2); a
//! hireling's skill sheet (companions' home plan PR 4).

use bevy::prelude::*;
use serde::Deserialize;
use shared::companion::CompanionKind;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::rng::Seed;

use super::{Rolled, give};
use crate::debug_api::{BrpResult, Value, json, params, refused};
use crate::{Connections, ServerOptions, ServerWorlds};

#[derive(Deserialize)]
pub(crate) struct CompanionParams {
    /// Which connected player, in `server.state`'s order.
    #[serde(default)]
    player: usize,
    /// A kind of creature to give them as a companion (`"Wolf"`).
    give: Option<CreatureKind>,
    /// Its name (its kind's if missing).
    name: Option<String>,
    /// `Pet` (the default), `Hireling` or `Escort`.
    #[serde(default)]
    kind: Option<CompanionKind>,
    /// What its body is rolled from (a new one each time if missing).
    seed: Option<u64>,
    /// Checks their limits and the group's size, as a real one would be.
    #[serde(default)]
    check: bool,
    /// A companion of theirs to knock out.
    knock_out: Option<Id>,
}

/// `server.companion { "player": 0, "give": "Wolf", "name": "Rex" }`: gives
/// the player a companion (beside them next tick) or knocks one out
/// (`knock_out`), then lists theirs with their mobs where they are.
pub(crate) fn companion(
    In(request): In<Option<Value>>,
    mut connections: ResMut<Connections>,
    mut worlds: ResMut<ServerWorlds>,
    options: Res<ServerOptions>,
) -> BrpResult {
    let asked: CompanionParams = params(request)?;
    let player = asked.player;
    let client = (connections.clients_mut().get_mut(player))
        .ok_or_else(|| refused(format!("no player {player}")))?;
    let world = worlds.of(client.world);
    let mut given = None;
    if let Some(creature) = asked.give {
        let seed = Seed::new(
            asked
                .seed
                .unwrap_or_else(|| crate::ids::new_id().seed().value()),
        );
        let name = (asked.name.clone()).unwrap_or_else(|| format!("{creature:?}"));
        let kind = asked.kind.unwrap_or(CompanionKind::Pet);
        let size = asked.check.then(|| options.group_size());
        let rolled = Rolled::new(creature, seed);
        let id = give(client, world, (rolled, kind, name), size)
            .map_err(|why| refused(format!("refused: {why:?}")))?;
        given = Some(id);
    }
    if let Some(id) = asked.knock_out {
        let tick = world.action_clock.ticks();
        if !client.companions.ids().any(|one| one == id) || !world.knock_out_companion(id, tick) {
            return Err(refused(format!("no companion {id:?} of theirs on a level")));
        }
    }
    let list: Vec<Value> = (client.companions.kept.iter())
        .map(|kept| {
            let id = kept.save.companion.id;
            let mob = world.escortee_at(id);
            json!({
                "id": id,
                "name": kept.save.companion.name,
                "kind": format!("{:?}", kept.save.companion.kind),
                "creature": kept.save.creature,
                "stance": format!("{:?}", kept.save.companion.stance),
                "out": kept.save.out,
                "level": mob.map(|(place, _)| json!(place)),
                "spot": mob.map(|(_, spot)| json!([spot.x, spot.y])),
                "held": kept.held.is_some(),
                // A hireling's sheet (companions' home plan PR 4): each
                // known node's whole percentage, by path.
                "skills": kept.save.skills.as_ref().map(|sheet| {
                    (sheet.known())
                        .map(|(id, _)| (id.path().to_string(), sheet.percent(id)))
                        .collect::<std::collections::BTreeMap<_, _>>()
                }),
                // Its spellbook (PR 5): each spell's key as the grimoire
                // or `SpellKey` names it.
                "spells": kept.save.spellbook.as_ref().map(|book| {
                    (book.iter())
                        .map(|kept| format!("{:016x}", shared::spell::SpellKey::of(&kept.spell).0))
                        .collect::<Vec<_>>()
                }),
            })
        })
        .collect();
    Ok(json!({ "character": client.character_id, "given": given, "companions": list }))
}
