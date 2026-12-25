//! Taking in what the server says about quests.

use bevy::prelude::*;
use shared::protocol::{InnNews, QuestNews, QuestState, ServerMessage};

use super::{
    BossMarks, DoorMarkers, FindMarks, GateQuests, InnBook, InnDots, InnMarks, InnWayBack,
    LevelDots, QuestBook, QuestPlanets,
};
use crate::connection::FromServer;

pub(super) fn read_server(
    mut from_server: MessageReader<FromServer>,
    mut book: ResMut<QuestBook>,
    (mut doors, mut gates): (ResMut<DoorMarkers>, ResMut<GateQuests>),
    (mut planets, mut dots): (ResMut<QuestPlanets>, ResMut<LevelDots>),
    (mut bosses, mut finds, mut escort): (
        ResMut<BossMarks>,
        ResMut<FindMarks>,
        ResMut<crate::common::EscortGait>,
    ),
    (mut inn, mut inn_marks): (ResMut<InnBook>, ResMut<InnMarks>),
    (mut inn_dots, mut way_back): (ResMut<InnDots>, ResMut<InnWayBack>),
) {
    for FromServer(message) in from_server.read() {
        match message {
            // (A welcome may be from another server, or another world.)
            ServerMessage::Welcome { .. } => {
                *book = QuestBook::default();
                *doors = DoorMarkers::default();
                *gates = GateQuests::default();
                *planets = QuestPlanets::default();
                *dots = LevelDots::default();
                *bosses = BossMarks::default();
                *finds = FindMarks::default();
                *escort = crate::common::EscortGait::default();
                *inn = InnBook::default();
                *inn_marks = InnMarks::default();
                *inn_dots = InnDots::default();
                *way_back = InnWayBack::default();
            }
            ServerMessage::Quest(QuestNews::Inn(InnNews::Dots(told))) => {
                inn_dots.0.clone_from(told);
            }
            ServerMessage::Quest(QuestNews::Inn(InnNews::WayBack(told))) => way_back.0 = *told,
            ServerMessage::Quest(QuestNews::Inn(news)) => take_inn(news, &mut inn, &mut inn_marks),
            // Following a town quest stops following Garrick's (the server
            // says nothing more of it).
            ServerMessage::Quest(QuestNews::Tracked(Some(id))) => {
                book.tracked = Some(*id);
                if inn.tracked.is_some() {
                    inn.tracked = None;
                }
            }
            ServerMessage::Quest(QuestNews::Escort {
                gait,
                with,
                at_gates,
            }) => {
                book.escorting.clone_from(with);
                book.at_gates = at_gates.iter().copied().collect();
                escort.set_if_neq(crate::common::EscortGait(*gait));
            }
            ServerMessage::Quest(QuestNews::Finds(told)) => finds.0.clone_from(told),
            ServerMessage::Quest(QuestNews::Bosses(told)) => {
                bosses.0 = told.iter().map(|mark| (mark.id, mark.sign)).collect();
            }
            ServerMessage::Quest(QuestNews::Dots(told)) => {
                dots.0 = (told.iter())
                    .map(|quest| (quest.id, quest.cells.clone()))
                    .collect();
            }
            ServerMessage::Quest(QuestNews::Planets(told)) => {
                gates.0 = (told.iter())
                    .filter(|planet| planet.taken)
                    .map(|planet| (planet.world, planet.ready))
                    .collect();
                planets.0.clone_from(told);
            }
            ServerMessage::Quest(news) => take(news, &mut book, &mut doors),
            _ => {}
        }
    }
}

fn take(news: &QuestNews, book: &mut QuestBook, doors: &mut DoorMarkers) {
    match news {
        QuestNews::Log {
            quests,
            dailies,
            tracked,
        } => {
            book.entries = (quests.iter())
                .map(|entry| (entry.id, entry.clone()))
                .collect();
            book.dailies.clone_from(dailies);
            book.tracked = *tracked;
        }
        QuestNews::Tracked(tracked) => book.tracked = *tracked,
        QuestNews::Ahead(ahead) => book.ahead.clone_from(ahead),
        QuestNews::Changed(entry) => {
            book.entries.insert(entry.id, entry.clone());
        }
        QuestNews::Markers { town, markers } => {
            doors.town = Some(*town);
            doors.markers = markers.iter().copied().collect();
        }
        _ => {}
    }
}

fn take_inn(news: &InnNews, inn: &mut InnBook, marks: &mut InnMarks) {
    match news {
        InnNews::Book { entries, tracked } => {
            inn.entries = (entries.iter())
                .map(|entry| (entry.quest, entry.clone()))
                .collect();
            inn.tracked = *tracked;
        }
        InnNews::Changed(entry) => {
            inn.entries.insert(entry.quest, entry.clone());
            // A quest given up or handed in is no longer followed.
            let ended = !matches!(entry.state, QuestState::Taken | QuestState::Ready);
            if ended && inn.tracked == Some(entry.quest) {
                inn.tracked = None;
            }
        }
        InnNews::Markers(told) => marks.0 = told.iter().copied().collect(),
        _ => {}
    }
}
