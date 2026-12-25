//! Naming a pet (companions plan PR 7): a requester asking what to call a
//! pet newly owned (bought, later tamed), its name as sold filled in, and
//! the same for Rename on any companion in the Companions panel. OK sends
//! `CompanionAsk::Rename` (the server checks the name, as for characters);
//! Cancel, or a press outside, keeps the name it has.

use bevy::prelude::*;
use shared::companion::{CompanionAsk, CompanionKind, CompanionNews};
use shared::id::Id;
use shared::protocol::ClientMessage;

use super::markup::NAMING;
use crate::common::companions::OwnCompanions;
use crate::connection::{ConnectionGone, ToServer};
use crate::dom::{Dom, UiEvent, UiValue, document, top_strip};

/// Who is waiting to be named, and who is being.
#[derive(Resource, Default)]
pub(super) struct Naming {
    /// Told of every companion since joining, so a new one is newly owned.
    pub(super) heard: bool,
    /// Companions to ask about in turn, and whether each is new.
    pub(super) waiting: Vec<(Id, bool)>,
    /// The one asked about now, and what is typed.
    asking: Option<(Id, String)>,
    /// Asking about another: fill the requester in.
    fresh: bool,
}

impl Naming {
    /// The pets in `news` not in `owned` before it, to be named, once every
    /// companion has been told since joining.
    pub(super) fn hear(&mut self, owned: &OwnCompanions, news: &CompanionNews) {
        let new: Vec<_> = match news {
            CompanionNews::All(all) => all.iter().collect(),
            CompanionNews::Changed(one) => vec![one.as_ref()],
            _ => return,
        };
        let heard = std::mem::replace(&mut self.heard, true);
        if !heard && matches!(news, CompanionNews::All(_)) {
            return;
        }
        for one in new {
            let id = one.companion.id;
            if one.companion.kind == CompanionKind::Pet && owned.get(id).is_none() {
                self.waiting.push((id, true));
            }
        }
    }

    /// Rename pressed for `who`: asked about next.
    pub(super) fn rename(&mut self, who: Id) {
        self.waiting.retain(|&(id, _)| id != who);
        self.waiting.insert(0, (who, false));
    }
}

pub(super) fn spawn_naming(mut commands: Commands) {
    commands.spawn(document(&NAMING)).insert(top_strip());
}

/// With no server to tell, nobody is being named: the requester goes. A pet
/// keeps the name it has (Rename is in the Companions panel), and all are
/// told of again on joining.
pub(super) fn stop_naming(_: On<ConnectionGone>, mut naming: ResMut<Naming>, mut dom: Dom) {
    *naming = Naming::default();
    dom.set_flag("naming/dialog", "hidden", true);
}

/// Asks about the next one waiting, while nothing else is asked.
pub(super) fn show_naming(mut naming: ResMut<Naming>, owned: Res<OwnCompanions>, mut dom: Dom) {
    if naming.asking.is_none() && !naming.waiting.is_empty() {
        let (who, new) = naming.waiting.remove(0);
        let Some(one) = owned.get(who) else {
            return;
        };
        let name = one.companion.name.clone();
        let question = match new {
            true => format!("What will you call your new {}?", animal_of(one)),
            false => format!("What will you call {name} now?"),
        };
        dom.set_text("naming/question", question);
        dom.set("naming/name", "value", &name);
        naming.asking = Some((who, name));
        naming.fresh = true;
    }
    if std::mem::take(&mut naming.fresh) {
        dom.set_flag("naming/dialog", "hidden", false);
    }
}

/// What kind of animal it is, in a few words ("rabbit").
fn animal_of(one: &shared::companion::Owned) -> String {
    one.look.kind.def().name.to_lowercase()
}

/// Typing keeps the name; OK asks for it, Cancel (or a press outside)
/// keeps the old one.
pub(super) fn answer_naming(
    mut events: MessageReader<UiEvent>,
    mut naming: ResMut<Naming>,
    mut to_server: MessageWriter<ToServer>,
    mut dom: Dom,
) {
    for event in events.read() {
        let ("naming", name) = event.id.parts() else {
            continue;
        };
        let done = match (name, &event.value) {
            ("name", UiValue::Text(typed)) => {
                if let Some((_, kept)) = naming.asking.as_mut() {
                    typed.clone_into(kept);
                }
                false
            }
            ("ok", UiValue::Pressed) => {
                if let Some((who, name)) = naming.asking.clone() {
                    let ask = CompanionAsk::Rename { who, name };
                    to_server.write(ToServer(ClientMessage::Companion(ask)));
                }
                true
            }
            ("cancel", UiValue::Pressed) | (_, UiValue::Dismissed) => true,
            _ => false,
        };
        if done {
            naming.asking = None;
            dom.set_flag("naming/dialog", "hidden", true);
        }
    }
}
