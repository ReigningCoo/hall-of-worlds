//! Every tick, each player: their tutorial on joining, and the marker over
//! Garrick in their inn instance when it changes (as boss signs are sent):
//! "!" with a quest to offer, a grey "?" while one is under way, "?" when it
//! is ready, none once the chain is done.

use shared::id::Id;
use shared::mob::Occupation;
use shared::protocol::{InnNews, Marker};
use shared::quest::QuestKind;
use shared::tutorial::TutorialStage;

use super::news::{tell, tell_book};
use crate::ServerWorld;
use crate::connections::{Client, Phase};

/// Tells each playing client in `world` what has changed of its tutorial.
pub(crate) fn follow_tutorial(clients: &mut [Client], world: &mut ServerWorld) {
    for client in clients.iter_mut() {
        if client.phase != Phase::Playing || client.is_gone() {
            continue;
        }
        if !client.inn.tutorial.told && !tell_book(client) {
            continue;
        }
        let markers = markers(client, world);
        if markers != client.inn.tutorial.markers {
            client.inn.tutorial.markers = markers.clone();
            let _ = tell(client, InnNews::Markers(markers));
        }
    }
}

/// The marker over each Garrick the player can see on their level of the
/// inn.
fn markers(client: &Client, world: &ServerWorld) -> Vec<(Id, Marker)> {
    let marker = match client.inn.tutorial.saved.book.stage() {
        TutorialStage::Offered(_) => Marker::Available(QuestKind::Normal),
        TutorialStage::UnderWay(_) => Marker::Taken,
        TutorialStage::Ready(_) => Marker::Ready(QuestKind::Normal),
        TutorialStage::Finished => return Vec::new(),
    };
    let Some(visit) = client.visit.as_ref().filter(|visit| visit.id().is_inn()) else {
        return Vec::new();
    };
    let Some(population) = world.populations.0.get(&visit.population()) else {
        return Vec::new();
    };
    let me = client.entity_id();
    (population.mobs.iter())
        .filter(|mob| (mob.title.as_ref()).is_some_and(|t| t.occupation == Occupation::Innkeeper))
        .filter(|mob| mob.seen_by.is_none_or(|who| who == me))
        .map(|mob| (mob.id, marker))
        .collect()
}
