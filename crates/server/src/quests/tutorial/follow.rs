//! Every tick, each player: their tutorial on joining, and the marker over
//! Garrick in their inn instance when it changes (as boss signs are sent):
//! "!" with a quest to offer, a grey "?" while one is under way, "?" when it
//! is ready, none once the chain is done; and a "?" over the cook or the
//! barkeeps while a step waits on them. With them, where the maps point to
//! those who want the player (`dots.rs`).

use shared::id::Id;
use shared::mob::Occupation;
use shared::protocol::{InnNews, Marker};
use shared::quest::QuestKind;
use shared::tutorial::{Deed, TutorialBook, TutorialStage};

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
            let _ = tell(client, InnNews::Markers(markers.clone()));
        }
        let dots = super::dots::dots(client, world, &markers);
        if dots != client.inn.tutorial.dots {
            client.inn.tutorial.dots = dots.clone();
            let _ = tell(client, InnNews::Dots(dots));
        }
        let way_back = super::way_back::way_back(client, world);
        if way_back != client.inn.tutorial.way_back {
            client.inn.tutorial.way_back = way_back;
            let _ = tell(client, InnNews::WayBack(way_back));
        }
    }
}

/// The markers the player can see on their level of the inn: over each
/// Garrick by their stage, and while a step waits on one of the staff (the
/// cook or a barkeep to talk to, a barkeep to buy from) a "?" over each of
/// them too.
fn markers(client: &Client, world: &ServerWorld) -> Vec<(Id, Marker)> {
    let book = &client.inn.tutorial.saved.book;
    let marker = match book.stage() {
        TutorialStage::Offered(_) => Marker::Available(QuestKind::Normal),
        TutorialStage::UnderWay(_) => Marker::Taken,
        TutorialStage::Ready(_) => Marker::Ready(QuestKind::Normal),
        TutorialStage::Finished => return Vec::new(),
    };
    let staff = staff_wanted(book);
    let Some(visit) = client.visit.as_ref().filter(|visit| visit.id().is_inn()) else {
        return Vec::new();
    };
    let Some(population) = world.populations.0.get(&visit.population()) else {
        return Vec::new();
    };
    let me = client.entity_id();
    (population.mobs.iter())
        .filter(|mob| mob.seen_by.is_none_or(|who| who == me))
        .filter_map(|mob| match mob.title.as_ref()?.occupation {
            Occupation::Innkeeper => Some((mob.id, marker)),
            occupation if staff == Some(occupation) => {
                Some((mob.id, Marker::Ready(QuestKind::Normal)))
            }
            _ => None,
        })
        .collect()
}

/// Who of the staff the chain's step under way waits on, if anyone.
pub(super) fn staff_wanted(book: &TutorialBook) -> Option<Occupation> {
    let (quest, step) = (book.taken?, book.step_at()?);
    match &quest.chapter().steps.get(step)?.deed {
        Deed::TalkedTo(occupation) => Some(*occupation),
        Deed::Bought => Some(Occupation::Barkeep),
        _ => None,
    }
}
