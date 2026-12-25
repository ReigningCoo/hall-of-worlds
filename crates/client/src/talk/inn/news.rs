//! What the server says of the inn's folk: what one has to say (opening
//! their panel), a quest handed in to Garrick, and something asked that
//! couldn't be done.

use bevy::prelude::*;
use shared::id::Id;
use shared::inn::sells_rooms;
use shared::mob::Occupation;
use shared::protocol::{InnNews, QuestNews, ServerMessage};

use super::state::{InnTab, InnTalk, InnTalks, RoomsHad};
use crate::common::{HoverName, Other, SpotPosition, Wording};
use crate::connection::FromServer;
use crate::dom::{DocumentOf, Dom, document, top_strip};
use crate::player::Player;
use crate::quests::plain;
use crate::talk::markup::TALK;
use crate::talk::words::refusal;
use crate::talk::{AT, NEXT_AT};
use crate::widgets::UiId;

pub(in crate::talk) fn read_inn_news(
    mut from_server: MessageReader<FromServer>,
    wording: Res<Wording>,
    names: Query<(&Other, &HoverName)>,
    player: Single<&SpotPosition, With<Player>>,
    (mut open, mut rooms): (ResMut<InnTalks>, ResMut<RoomsHad>),
    mut dom: Dom,
    mut commands: Commands,
) {
    for FromServer(message) in from_server.read() {
        let ServerMessage::Quest(QuestNews::Inn(news)) = message else {
            continue;
        };
        match news {
            InnNews::Talk {
                mob,
                occupation,
                offer,
            } => {
                let name = (names.iter())
                    .find(|(other, _)| other.id == *mob)
                    .map(|(_, name)| name.0.clone());
                let opened_at = player.0.cell();
                let who = (*mob, *occupation, opened_at);
                let talk = open_panel(&mut open, who, name, &mut dom, &mut commands);
                talk.offer = *offer;
                talk.dirty = true;
            }
            InnNews::TurnedIn(quest) => {
                for talk in &mut open.0 {
                    if talk.occupation == Occupation::Innkeeper {
                        talk.ended = Some(*quest);
                        talk.refused = None;
                        talk.dirty = true;
                    }
                }
            }
            InnNews::Refused { why, .. } => {
                for talk in &mut open.0 {
                    if talk.occupation == Occupation::Innkeeper {
                        talk.refused = Some(refusal(&wording.0, *why));
                        talk.dirty = true;
                    }
                }
            }
            // A quest moving on: what the folk say may change with it.
            InnNews::Changed(_) | InnNews::Book { .. } => {
                for talk in &mut open.0 {
                    talk.dirty = true;
                }
            }
            InnNews::Markers(_) | InnNews::Dots(_) | InnNews::Began(_) | InnNews::WayBack(_) => {}
            InnNews::Rooms(tiers) => {
                // One more than before: whoever sold it says so.
                let bought = rooms.0.is_some_and(|had| had != *tiers);
                rooms.0 = Some(*tiers);
                for talk in open.0.iter_mut().filter(|t| sells_rooms(t.occupation)) {
                    talk.sold = bought;
                    talk.rooms_refused = None;
                    talk.dirty = true;
                }
            }
            InnNews::RoomRefused { why, .. } => {
                for talk in open.0.iter_mut().filter(|t| sells_rooms(t.occupation)) {
                    talk.rooms_refused = Some(plain(&wording.0, why.message()));
                    talk.sold = false;
                    talk.dirty = true;
                }
            }
        }
    }
}

/// The panel on `mob`, opened if it isn't open yet, titled with their name
/// as shown on hover ("Garrick Tailor, innkeeper").
fn open_panel<'a>(
    open: &'a mut InnTalks,
    (mob, occupation, opened_at): (Id, Occupation, (i64, i64)),
    name: Option<String>,
    dom: &mut Dom,
    commands: &mut Commands,
) -> &'a mut InnTalk {
    if open.of(mob).is_none() {
        let at = AT + NEXT_AT * open.0.len() as f32;
        // One of several documents alike, by mob: `talk#<mob>/panel`.
        let panel = (commands.spawn((document(&TALK), DocumentOf(mob))))
            .insert(top_strip())
            .id();
        let id = UiId::of("talk", mob, "panel").to_string();
        dom.set(&id, "title", name.as_deref().unwrap_or_default());
        dom.start_at(&id, at);
        open.0.push(InnTalk {
            mob,
            occupation,
            panel,
            opened_at,
            offer: None,
            ended: None,
            refused: None,
            tab: InnTab::Talk,
            rooms_refused: None,
            sold: false,
            dirty: true,
        });
    }
    let talk = open.of(mob).expect("opened above");
    talk.occupation = occupation;
    talk.opened_at = opened_at;
    talk
}
