//! The bar while picking (action feedback plan PR 3): "Picking Sage" from
//! when the server says a pick has begun (`PickNews::Started`, with its time)
//! until what was picked arrives, called off if it is refused then. A pick
//! quicker than `QUICK` shows none.

use bevy::prelude::*;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::fruit::Fruits;
use shared::fungus::Fungi;
use shared::protocol::{PickNews, ServerMessage};
use shared::vegetable::Vegetables;

use crate::character::CharacterSheet;
use crate::common::{
    CurrentDungeon, HerbTable, ProgressAsk, ProgressFill, Wording, fungus_key_name,
};
use crate::connection::FromServer;

/// The bar's key.
const KEY: &str = "pick";

/// Picks quicker than this, in seconds, show no bar.
const QUICK: f64 = 0.25;

/// What is at `(x, y)` to pick, by name: the herb, fruit or vegetable's, a
/// fungus's as the character knows it ("Unknown mushroom").
fn name_at(
    dungeon: &CurrentDungeon,
    table: &HerbTable,
    (sheet, wording): (&CharacterSheet, &Wording),
    (x, y): (i64, i64),
) -> Option<String> {
    let level = &dungeon.level;
    if let Some(plant) = level.fruit_at(x, y) {
        return Some(Fruits::built_in().get(&plant.fruit)?.name.clone());
    }
    if let Some(plant) = level.vegetable_at(x, y) {
        return Some(Vegetables::built_in().get(&plant.vegetable)?.name.clone());
    }
    if let Some(patch) = level.fungus_at(x, y) {
        Fungi::built_in().get(&patch.fungus)?;
        return Some(fungus_key_name(&patch.fungus, &sheet.0.fungi, &wording.0));
    }
    let patch = level.herb_at(x, y)?;
    Some(table.get(&patch.herb)?.name.clone())
}

/// Opens the bar as a pick begins, finishes it as the harvest arrives and
/// calls it off when refused.
pub(in crate::dungeon_map) fn show_pick_bar(
    mut from_server: MessageReader<FromServer>,
    time: Res<Time>,
    (dungeon, table): (Res<CurrentDungeon>, Res<HerbTable>),
    (sheet, wording): (Res<CharacterSheet>, Res<Wording>),
    mut open: Local<bool>,
    mut asks: MessageWriter<ProgressAsk>,
) {
    let now = time.elapsed_secs_f64();
    for FromServer(message) in from_server.read() {
        let ServerMessage::Pick(news) = message else {
            continue;
        };
        match news {
            &PickNews::Started { x, y, takes } => {
                let seconds = f64::from(takes) / ACTION_TICKS_PER_SECOND;
                if seconds < QUICK {
                    continue;
                }
                let name = name_at(&dungeon, &table, (&sheet, &wording), (x, y));
                let text = name.map_or("Picking".to_owned(), |name| format!("Picking {name}"));
                let fill = ProgressFill::timed(now, seconds);
                asks.write(ProgressAsk::open(KEY, text, fill));
                *open = true;
            }
            PickNews::Refused { .. } if *open => {
                *open = false;
                asks.write(ProgressAsk::Cancel(KEY.to_owned()));
            }
            PickNews::Refused { .. } => {}
            _ if *open => {
                *open = false;
                asks.write(ProgressAsk::Finish(KEY.to_owned()));
            }
            _ => {}
        }
    }
}
