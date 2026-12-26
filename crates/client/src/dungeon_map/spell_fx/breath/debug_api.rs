//! `client.breath`: a breath drawn, or out, from the nearest creature with a
//! breath in sight, the way it faces, as if the server had told of it: for
//! screenshots of every kind. See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params, refused};
use shared::breath::{Aim, BreathKind, Cone, Way, breather};
use shared::combat::Body;
use shared::protocol::{BreathNews, ServerMessage};
use shared::spot::{CELL_SPAN, Spot};

use crate::common::{CurrentDungeon, DrawnGround, Facing, Other, SmoothPosition};
use crate::connection::FromServer;
use crate::player::Player;

pub(crate) fn add(app: &mut App) {
    app.add_debug_method("client.breath", breath);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    /// By name: `"Fire"`, `"Cold"`, `"Steam"` or `"Poison"`.
    kind: String,
    /// Which mouth, 0 the first.
    #[serde(default)]
    mouth: u8,
    /// Out now, rather than being drawn.
    #[serde(default)]
    out: bool,
    /// How long it is drawn for.
    #[serde(default = "millis")]
    millis: u32,
}

fn millis() -> u32 {
    1500
}

/// `client.breath {kind, mouth?, out?, millis?}`: answers whose it is.
fn breath(
    In(request): In<Option<Value>>,
    dungeon: Res<CurrentDungeon>,
    ground: Res<DrawnGround>,
    player: Query<&SmoothPosition, With<Player>>,
    others: Query<(&Other, &SmoothPosition, &Facing)>,
    mut from_server: MessageWriter<FromServer>,
) -> BrpResult {
    let asked: Params = params(request)?;
    let kind = (BreathKind::ALL.into_iter())
        .find(|kind| kind.name().eq_ignore_ascii_case(&asked.kind))
        .ok_or_else(|| refused(format!("no breath {:?}", asked.kind)))?;
    let from = player.single().copied().unwrap_or_default();
    let away = |at: &SmoothPosition| (at.x - from.x).hypot(at.y - from.y);
    let (other, at, facing, breather) = (others.iter())
        .filter_map(|(other, at, facing)| Some((other, at, facing, breather(other.kind)?)))
        .min_by(|a, b| away(a.1).total_cmp(&away(b.1)))
        .ok_or_else(|| refused("nobody in sight breathes"))?;
    let (who, mouth) = (other.id, asked.mouth);
    let news = if asked.out {
        let units = |cells: f64| (cells * CELL_SPAN as f64) as i64;
        let spot = Spot {
            x: units(at.x),
            y: units(at.y),
        };
        let body = Body::on(ground.relief.as_ref(), spot, other.size);
        let aim = Aim {
            heading: facing.0,
            way: Way::level(facing.0),
        };
        let cone = Cone::of(&body, &aim, &breather);
        BreathNews::Out {
            who,
            mouth,
            kind,
            from: cone.mouth.at,
            ends: cone.ends(&dungeon.level),
        }
    } else {
        BreathNews::Begun {
            who,
            mouth,
            kind,
            millis: asked.millis,
        }
    };
    from_server.write(FromServer(ServerMessage::Breath(news)));
    Ok(json!({ "who": who, "at": [at.x, at.y] }))
}
