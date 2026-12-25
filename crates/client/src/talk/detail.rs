//! One quest in full, as words: on offer (its story, what to do, what it pays,
//! Accept and Decline), under way or done (how far along, Complete when every
//! step is done), or just handed in (the giver's last words).

use shared::lang::Lang;
use shared::protocol::{Ahead, LogEntry, OfferState, QuestState};
use shared::quest::{DungeonWay, Target};
use shared::story::{PlaceKind, RewardPart, Story};

use super::OpenTalk;
use crate::quests::{QuestBook, or_partly, plain, reward_line, step_lines};

/// What the detail shows, and which buttons.
pub(super) struct Detail {
    pub(super) title: String,
    pub(super) paragraphs: Vec<String>,
    pub(super) steps_head: String,
    pub(super) steps: Vec<String>,
    pub(super) reward: String,
    /// On offer: Accept and Decline (else Back).
    pub(super) accept: bool,
    /// What Accept says: more for a quest that starts at once.
    pub(super) accept_words: String,
    /// Every step done: Complete.
    pub(super) turn_in: bool,
    /// Under way with a dungeon of the giver's own: the button's words
    /// ("Enter Cellar").
    pub(super) enter: Option<String>,
}

/// The quest a panel shows in full, if it shows one.
pub(super) fn detail_of(talk: &OpenTalk, book: &QuestBook, lang: &Lang) -> Option<Detail> {
    if let Some((id, ending)) = &talk.ended {
        let entry = book.entries.get(id)?;
        return Some(Detail {
            title: or_partly(entry.story.title(lang)),
            paragraphs: vec![or_partly(entry.story.ending_text(lang, ending))],
            steps_head: String::new(),
            steps: Vec::new(),
            reward: reward_line(lang, &entry.reward),
            accept: false,
            accept_words: String::new(),
            turn_in: false,
            enter: None,
        });
    }
    let offer = talk
        .offers
        .iter()
        .find(|offer| Some(offer.id) == talk.chosen)?;
    match &offer.state {
        OfferState::Available {
            story,
            reward: pays,
            ahead,
            heard,
        } => {
            let steps =
                (0..story.facts.asks.len()).map(|ask| or_partly(story.step_text(lang, ask, 0)));
            let mut detail = Detail {
                accept: true,
                accept_words: accept_words(place_kind(story), lang),
                turn_in: false,
                ..about(story, steps.collect(), pays, lang)
            };
            // Who put in a good word for them (owner: "I heard you helped X").
            if let Some(heard) = heard {
                detail
                    .paragraphs
                    .insert(0, super::words::heard_text(lang, heard));
            }
            // Its boss is already dead, or its item found: the player says so
            // (owner).
            match ahead {
                Some(Ahead::Slain) => detail.paragraphs.push(plain(lang, "talk-dealt-with")),
                Some(Ahead::Found) => detail.paragraphs.push(plain(lang, "talk-found")),
                None => {}
            }
            Some(detail)
        }
        OfferState::Taken | OfferState::Ready => {
            let entry = book.entries.get(&offer.id)?;
            Some(Detail {
                accept: false,
                // The log moves on as steps are done; the offer only when
                // the giver is asked again.
                turn_in: entry.state == QuestState::Ready,
                enter: enter_words(entry, lang),
                ..about(&entry.story, step_lines(entry, lang), &entry.reward, lang)
            })
        }
        OfferState::Locked(_) => None,
    }
}

/// A quest's name, story, steps (then going back to the giver) and reward.
fn about(story: &Story, mut steps: Vec<String>, pays: &[RewardPart], lang: &Lang) -> Detail {
    steps.push(or_partly(story.return_text(lang)));
    Detail {
        title: or_partly(story.title(lang)),
        paragraphs: or_partly_all(story.paragraphs_text(lang)),
        steps_head: plain(lang, "talk-steps"),
        steps,
        reward: reward_line(lang, pays),
        accept: false,
        accept_words: String::new(),
        turn_in: false,
        enter: None,
    }
}

/// The words of the button taking a quest. One in the giver's own cellar takes
/// the character straight down into it, so it says so (owner).
pub(super) fn accept_words(place: Option<PlaceKind>, lang: &Lang) -> String {
    let key = match place {
        Some(PlaceKind::Cellar) => "talk-accept-cellar",
        _ => "talk-accept",
    };
    plain(lang, key)
}

/// The kind of place a quest's story sends the character to.
fn place_kind(story: &Story) -> Option<PlaceKind> {
    let place = story.facts.place.as_ref();
    place.map(|place| place.description.kind)
}

/// The words of the button going into a quest's own dungeon by its giver's
/// door, while it is under way.
fn enter_words(entry: &LogEntry, lang: &Lang) -> Option<String> {
    let way = entry.steps.iter().find_map(|step| match step.target {
        Target::Dungeon { way, .. } => Some(way),
        _ => None,
    })?;
    let key = match way {
        DungeonWay::Cellar => "talk-enter-cellar",
        // Gone into from the world map.
        DungeonWay::Hidden => return None,
    };
    (entry.state == QuestState::Taken).then(|| plain(lang, key))
}

fn or_partly_all(written: Result<Vec<String>, shared::lang::RenderError>) -> Vec<String> {
    written.unwrap_or_else(|error| vec![or_partly(Err(error))])
}
