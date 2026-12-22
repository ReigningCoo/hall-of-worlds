//! Thunder (sound effects plan PR 4): after lightning (`ServerMessage::
//! Lightning`, or the debug menu's Lightning Now), thunder as long after as
//! sound takes to come from where the bolt struck: a crack when near, a
//! rumble further off, quieter the further. A flash with no bolt told came
//! from somewhere about the player.

use bevy::prelude::*;
use shared::protocol::{ServerMessage, Strike};
use shared::wilderness::SCALE;

use crate::common::{
    CurrentDungeon, GameView, LightningStrike, MapPosition, SoundCue, SpotPosition,
};
use crate::connection::FromServer;
use crate::player::Player;

/// Metres a cell: about 1.9 (`shared::combat`'s reach).
const METRES_PER_CELL: f32 = 1.9;
/// How fast sound goes, in metres a second.
const SOUND_SPEED: f32 = 343.0;
/// The longest wait for thunder, in seconds.
const LONGEST: f32 = 12.0;
/// How far a flash told with no bolt is taken to be, in cells.
const FLASH_CELLS: f32 = 300.0;
/// Nearer than this, in cells, thunder cracks rather than rumbles.
const NEAR_CELLS: f32 = 150.0;
/// From this far, in cells, thunder is at its quietest.
const FAR_CELLS: f32 = 2000.0;
/// The quietest thunder, as a share of full.
const QUIETEST: f32 = 0.3;

/// How long after a bolt `cells` away its thunder is heard, in seconds.
pub(super) fn thunder_delay(cells: f32) -> f32 {
    (cells.max(0.0) * METRES_PER_CELL / SOUND_SPEED).min(LONGEST)
}

/// The cue for thunder from a bolt `cells` away: its key and gain.
pub(super) fn thunder_cue(cells: f32) -> SoundCue {
    let key = match cells < NEAR_CELLS {
        true => "weather.thunder.near",
        false => "weather.thunder",
    };
    let far = (cells / FAR_CELLS).clamp(0.0, 1.0);
    SoundCue {
        gain: 1.0 - far * (1.0 - QUIETEST),
        ..SoundCue::plain(key)
    }
}

/// Thunder on its way: when it is heard (`Time`'s elapsed seconds), and how
/// far off it was made, in cells.
#[derive(Resource, Default)]
pub(super) struct Rolling(Vec<(f32, f32)>);

/// Where the player is, in cells of the wilderness: on its level, or a
/// world map point's middle cell; none in a site, whose cells are its own.
fn player_cells(
    (view, wild): (GameView, bool),
    spot: Option<&SpotPosition>,
    map: Option<&MapPosition>,
) -> Option<Vec2> {
    match view {
        GameView::Dungeon if !wild => None,
        GameView::Dungeon => spot.map(|at| {
            let (x, y) = at.0.cell();
            Vec2::new(x as f32, y as f32)
        }),
        _ => map.map(|at| {
            let cell = |point: i64| (point * SCALE + SCALE / 2) as f32;
            Vec2::new(cell(at.x), cell(at.y))
        }),
    }
}

/// How far a bolt struck from the player, in cells (a flash alone, about
/// the player: `FLASH_CELLS`).
fn bolt_cells(strike: Option<&Strike>, player: Option<Vec2>) -> f32 {
    match (strike, player) {
        (Some(strike), Some(player)) => {
            player.distance(Vec2::new(strike.x as f32, strike.y as f32))
        }
        _ => FLASH_CELLS,
    }
}

/// Sets thunder rolling after each flash, and plays it when due.
pub(super) fn thunder(
    time: Res<Time>,
    (view, dungeon): (Res<State<GameView>>, Res<CurrentDungeon>),
    player: Query<(Option<&SpotPosition>, Option<&MapPosition>), With<Player>>,
    mut from_server: MessageReader<FromServer>,
    mut strikes: MessageReader<LightningStrike>,
    mut rolling: ResMut<Rolling>,
    mut cues: MessageWriter<SoundCue>,
) {
    let now = time.elapsed_secs();
    let at = (player.single().ok())
        .and_then(|(spot, map)| player_cells((*view.get(), dungeon.is_wilderness()), spot, map));
    for FromServer(message) in from_server.read() {
        if let ServerMessage::Lightning { flash, strike } = message
            && (*flash || strike.is_some())
        {
            let cells = bolt_cells(strike.as_ref(), at);
            rolling.0.push((now + thunder_delay(cells), cells));
        }
    }
    for _ in strikes.read() {
        rolling
            .0
            .push((now + thunder_delay(FLASH_CELLS), FLASH_CELLS));
    }
    rolling.0.retain(|&(due, cells)| {
        let heard = now >= due;
        if heard {
            cues.write(thunder_cue(cells));
        }
        !heard
    });
}
