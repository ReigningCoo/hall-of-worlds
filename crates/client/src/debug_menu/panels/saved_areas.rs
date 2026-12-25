//! The Saved Areas the server has (saved areas plan PR 4), asked for when the
//! Dev Area or Save Area panel opens (`SavedAreaAsk::List`) and kept for them:
//! Dev Area's Generator lists them after the layouts, and Save Area asks
//! before saving over one. What the server says of them is told here too, in
//! every build.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, SavedAreaAsk, SavedAreaNews, ServerMessage};

use crate::connection::{FromServer, ToServer};
use crate::notices::Notify;

/// The Saved Areas' names, as the server last listed them, in its order.
#[derive(Resource, Default, Clone, Debug, PartialEq, Eq)]
pub(in crate::debug_menu) struct SavedAreaNames(pub(super) Vec<String>);

impl SavedAreaNames {
    pub(super) fn has(&self, name: &str) -> bool {
        self.0.iter().any(|it| it == name)
    }
}

/// What Dev Area's Generator calls a Saved Area, after the layouts.
pub(super) fn saved_label(name: &str) -> String {
    format!("{SAVED_PREFIX}{name}")
}

/// The words before a Saved Area's name in the Generator, and in the kept
/// preferences' generator.
pub(super) const SAVED_PREFIX: &str = "Saved: ";

/// Asks the server which Saved Areas there are.
pub(super) fn ask_for_list(to_server: &mut MessageWriter<ToServer>) {
    to_server.write(ToServer(ClientMessage::DevSavedArea(SavedAreaAsk::List)));
}

/// Keeps the server's list, and asks again after a save so a new name shows.
pub(super) fn keep_saved_area_names(
    mut from_server: MessageReader<FromServer>,
    mut names: ResMut<SavedAreaNames>,
    mut to_server: MessageWriter<ToServer>,
) {
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::SavedArea(SavedAreaNews::List(areas)) => {
                let listed = SavedAreaNames(areas.iter().map(|(name, _)| name.clone()).collect());
                if *names != listed {
                    *names = listed;
                }
            }
            ServerMessage::SavedArea(SavedAreaNews::Saved { .. }) => ask_for_list(&mut to_server),
            _ => {}
        }
    }
}

/// Refusals and saves as notices; the list in the log.
pub(super) fn tell_saved_area_news(
    mut from_server: MessageReader<FromServer>,
    mut notify: MessageWriter<Notify>,
) {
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
