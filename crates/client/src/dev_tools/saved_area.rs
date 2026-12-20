//! Saved Areas (`shared::saved_area`) from the developer tools:
//! `HOW_DEBUG_SAVED_AREA=name[,mobs[,count]]` starts in one, and what the
//! server says about them is shown as a notice (a refusal, a save) or logged
//! (the list).

use bevy::prelude::*;
use shared::protocol::{ClientMessage, SavedAreaAsk, SavedAreaNews, ServerMessage};
use shared::site::DevMobs;

use super::Start;
use super::dev_area::mobs_named;
use crate::common::GameView;
use crate::connection::{FromServer, ToServer};
use crate::notices::Notify;

const VARIABLE: &str = "HOW_DEBUG_SAVED_AREA";

pub(super) fn add(app: &mut App) {
    app.add_systems(Update, tell_news);
    let Ok(text) = std::env::var(VARIABLE) else {
        return;
    };
    let ask = match parse_saved_area(&text) {
        Ok(ask) => ask,
        Err(why) => {
            warn!("{VARIABLE}: {why}");
            return;
        }
    };
    app.add_systems(
        OnExit(GameView::Connecting),
        (move |mut to_server: MessageWriter<ToServer>| {
            to_server.write(ToServer(ClientMessage::DevSavedArea(ask.clone())));
        })
        .in_set(Start::Enter),
    );
}

/// `name,mobs,count`, mobs and count optional: `tavern`, `tavern,none`,
/// `tavern,wolf,3`.
pub(super) fn parse_saved_area(text: &str) -> Result<SavedAreaAsk, String> {
    let mut parts = text.split(',').map(str::trim);
    let name = parts.next().filter(|name| !name.is_empty());
    let name = name.ok_or("no name")?.to_owned();
    let mobs = parts.next();
    let count = parts.next().filter(|part| !part.is_empty());
    let count = count
        .map(|count| count.parse().map_err(|_| format!("no count {count:?}")))
        .transpose()?;
    enter(name, mobs, count)
}

/// Going into `name` with its own mobs or others by name.
pub(super) fn enter(
    name: String,
    mobs: Option<&str>,
    count: Option<u8>,
) -> Result<SavedAreaAsk, String> {
    let mobs: DevMobs = mobs_named(mobs, count)?;
    Ok(SavedAreaAsk::Enter { name, mobs })
}

/// Refusals and saves as notices; the list in the log.
fn tell_news(mut from_server: MessageReader<FromServer>, mut notify: MessageWriter<Notify>) {
    for FromServer(message) in from_server.read() {
        let ServerMessage::SavedArea(news) = message else {
            continue;
        };
        match news {
            SavedAreaNews::Refused(why) => {
                notify.write(Notify(format!("Not done: {why}")));
            }
            SavedAreaNews::Saved {
                name,
                levels,
                mobs,
                things,
            } => {
                let words = format!("Saved {name}: {levels} levels, {mobs} mobs, {things} things");
                notify.write(Notify(words));
            }
            SavedAreaNews::List(areas) => {
                for (name, faults) in areas {
                    debug!("Saved Area {name}: {}", faults.join("; "));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
