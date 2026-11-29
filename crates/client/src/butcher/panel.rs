//! The Butcher panel: one corpse's parts as the server tells this player
//! (`ButcherNews::Parts`), a row each with its weight and Take, in the
//! colour of the quality they would take it at (`colours.rs`), those beyond
//! them red with Take greyed. Asked again every `LOOK_EVERY` seconds while
//! open, so parts others take go from it too.

use bevy::prelude::*;
use shared::butchery::{PartOffer, Taking};
use shared::id::Id;
use shared::protocol::{ButcherAsk, ButcherNews, ClientMessage, ServerMessage};

use super::AT;
use super::markup::BUTCHER;
use crate::connection::{FromServer, ToServer};
use crate::dom::{Dom, UiEvent, UiValue, document, top_strip};

/// How often the open panel asks again what is left, in seconds.
const LOOK_EVERY: f32 = 2.0;

/// The panel open, one at a time.
pub(super) struct OpenPanel {
    pub(super) corpse: Id,
    pub(super) panel: Entity,
    /// What the server last told is left, once it has.
    pub(super) parts: Option<Vec<PartOffer>>,
    /// What the rows show now.
    pub(super) shown: Option<Vec<PartOffer>>,
    /// Seconds since it last asked.
    since_look: f32,
}

#[derive(Resource, Default)]
pub(super) struct ButcherPanel(pub(super) Option<OpenPanel>);

impl ButcherPanel {
    /// A part's name by its slot, as last told.
    pub(super) fn name_of(&self, corpse: Id, slot: u8) -> Option<String> {
        let open = self.0.as_ref().filter(|open| open.corpse == corpse)?;
        let parts = open.parts.as_ref()?;
        let part = parts.iter().find(|part| part.slot == slot)?;
        Some(part.name.clone())
    }
}

/// Asks the server what is left in a corpse.
fn look(corpse: Id, to_server: &mut MessageWriter<ToServer>) {
    let ask = ButcherAsk::Look { corpse };
    to_server.write(ToServer(ClientMessage::Butcher(ask)));
}

/// Opens a corpse's panel, titled by its name, closing another's; raises
/// it if already open. Asks what is left.
pub(super) fn open_panel(
    panel: &mut ButcherPanel,
    (corpse, name): (Id, String),
    to_server: &mut MessageWriter<ToServer>,
    dom: &mut Dom,
    commands: &mut Commands,
) {
    if let Some(open) = &panel.0 {
        if open.corpse == corpse {
            dom.raise("butcher/panel");
            return;
        }
        commands.entity(open.panel).try_despawn();
    }
    let entity = commands.spawn(document(&BUTCHER)).insert(top_strip()).id();
    dom.set("butcher/panel", "title", &name);
    dom.start_at("butcher/panel", AT);
    panel.0 = Some(OpenPanel {
        corpse,
        panel: entity,
        parts: None,
        shown: None,
        since_look: 0.0,
    });
    look(corpse, to_server);
}

/// What the server tells of the open corpse's parts.
pub(super) fn read_parts(
    mut from_server: MessageReader<FromServer>,
    mut panel: ResMut<ButcherPanel>,
) {
    for FromServer(message) in from_server.read() {
        let ServerMessage::Butcher(ButcherNews::Parts { corpse, parts }) = message else {
            continue;
        };
        if let Some(open) = panel.0.as_mut().filter(|open| open.corpse == *corpse) {
            open.parts = Some(parts.clone());
        }
    }
}

/// A part's weight: "350 g", "4.8 kg".
pub(super) fn weight(grams: u32) -> String {
    match grams {
        0..1000 => format!("{grams} g"),
        _ => format!("{}.{} kg", grams / 1000, grams % 1000 / 100),
    }
}

/// Draws the rows again whenever what is left changes.
pub(super) fn show_parts(mut panel: ResMut<ButcherPanel>, mut dom: Dom) {
    let Some(open) = panel.0.as_mut() else {
        return;
    };
    if open.parts == open.shown {
        return;
    }
    let parts = open.parts.clone().unwrap_or_default();
    dom.set_flag("butcher/waiting", "hidden", true);
    dom.set_flag("butcher/empty", "hidden", !parts.is_empty());
    dom.set_flag("butcher/scroll", "hidden", parts.is_empty());
    dom.empty("butcher/parts");
    for (at, part) in parts.iter().enumerate() {
        dom.copy_template("butcher/part", "butcher/parts", at);
        dom.set_text(&format!("butcher/name.{at}"), &part.name);
        dom.set_text(&format!("butcher/weight.{at}"), weight(part.grams));
        let beyond = part.taking == Taking::Beyond;
        dom.set_flag(&format!("butcher/take.{at}"), "disabled", beyond);
    }
    open.shown = open.parts.clone();
}

/// Take asks the server for that part.
pub(super) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    panel: Res<ButcherPanel>,
    mut to_server: MessageWriter<ToServer>,
) {
    for event in events.read() {
        if event.id.parts() != ("butcher", "take") || event.value != UiValue::Pressed {
            continue;
        }
        let Some(open) = &panel.0 else {
            continue;
        };
        let shown = open.shown.as_deref().unwrap_or_default();
        let part = event.id.index().and_then(|at| shown.get(at));
        if let Some(part) = part.filter(|part| part.taking != Taking::Beyond) {
            let ask = ButcherAsk::Take {
                corpse: open.corpse,
                slot: part.slot,
            };
            to_server.write(ToServer(ClientMessage::Butcher(ask)));
        }
    }
}

/// Asks again every `LOOK_EVERY` seconds while open: others may take parts.
pub(super) fn look_again(
    time: Res<Time>,
    mut panel: ResMut<ButcherPanel>,
    mut to_server: MessageWriter<ToServer>,
) {
    let Some(open) = panel.0.as_mut() else {
        return;
    };
    open.since_look += time.delta_secs();
    if open.since_look >= LOOK_EVERY {
        open.since_look = 0.0;
        look(open.corpse, &mut to_server);
    }
}
