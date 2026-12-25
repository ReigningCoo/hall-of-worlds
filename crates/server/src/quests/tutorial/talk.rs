//! Talking to one of the inn's folk (`InnAsk::Talk`): from within
//! `TALK_CELLS_ALLOWED` of them in the player's own instance. Garrick tells
//! what he has to offer; any of the staff counts for a step that waits to talk to
//! their job (`Deed::TalkedTo`), and hands over what the quest gives then
//! (the cook's eggs and scroll). The story's quest is only to ask Garrick, so
//! talking to him hands it in: he walks off, and shouldn't have to be caught
//! again once he has been heard.

use shared::id::Id;
use shared::mob::Occupation;
use shared::protocol::{InnNews, InnOffer, InnOfferState};
use shared::recipe::RecipeForm;
use shared::tutorial::{Deed, Gift, TutorialStage};

use super::gifts::gift_items;
use super::news::tell;
use super::turn_in::turn_in;
use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::inn::{TALKED_TO, hold_staff};

use shared::tutorial::TALK_CELLS_ALLOWED;

/// The occupation of mob `id` if it is one of the inn's folk in the
/// player's instance (theirs alone, or everyone's) within reach.
pub(super) fn folk_in_reach(client: &Client, world: &ServerWorld, id: Id) -> Option<Occupation> {
    let visit = client.visit.as_ref().filter(|visit| visit.id().is_inn())?;
    let population = world.populations.0.get(&visit.population())?;
    let mob = population.mobs.iter().find(|mob| mob.id == id)?;
    let title = mob.title.as_ref()?;
    if mob.seen_by.is_some_and(|who| who != client.entity_id()) {
        return None;
    }
    let (x, y) = visit.position();
    let near = (mob.position.0 - x).abs().max((mob.position.1 - y).abs()) <= TALK_CELLS_ALLOWED;
    near.then_some(title.occupation)
}

/// Whether one of the folk with `occupation` is within reach of the player.
pub(super) fn beside(client: &Client, world: &ServerWorld, occupation: Occupation) -> bool {
    let Some(visit) = client.visit.as_ref() else {
        return false;
    };
    let Some(population) = world.populations.0.get(&visit.population()) else {
        return false;
    };
    (population.mobs.iter())
        .filter(|mob| {
            mob.title
                .as_ref()
                .is_some_and(|t| t.occupation == occupation)
        })
        .any(|mob| folk_in_reach(client, world, mob.id).is_some())
}

/// Talks to mob `id`. `false` if the client has gone.
pub(super) fn talk(client: &mut Client, world: &mut ServerWorld, id: Id) -> bool {
    let Some(occupation) = folk_in_reach(client, world, id) else {
        bevy::log::debug!("{} talked to someone not in reach", client.in_log());
        return true;
    };
    if let Some(visit) = &client.visit {
        hold_staff(world, visit.population(), id, TALKED_TO);
    }
    let before = client.inn.tutorial.saved.book.clone();
    super::deed(client, Deed::TalkedTo(occupation));
    if client.inn.tutorial.saved.book != before
        && let Some(quest) = before.taken
    {
        hand_out(client, world, quest, occupation);
    }
    let garrick = occupation == Occupation::Innkeeper;
    let mut book = client.inn.tutorial.saved.book.clone();
    let asked = book.story.filter(|&quest| garrick && book.turn_in(quest));
    let offer = garrick.then(|| offer(book.stage())).flatten();
    let news = InnNews::Talk {
        mob: id,
        occupation,
        offer,
    };
    tell(client, news) && asked.is_none_or(|quest| turn_in(client, world, quest, false))
}

/// What Garrick says of where the player stands.
fn offer(stage: TutorialStage) -> Option<InnOffer> {
    let (quest, state) = match stage {
        TutorialStage::Offered(quest) => (quest, InnOfferState::Available),
        TutorialStage::UnderWay(quest) => (quest, InnOfferState::Taken),
        TutorialStage::Ready(quest) => (quest, InnOfferState::Ready),
        TutorialStage::Finished => return None,
    };
    Some(InnOffer { quest, state })
}

/// The quest's handout from the staff talked to, if this talk was the step
/// that waits for them: into what is carried (or onto the ground), only ever
/// once. Taken again after giving it up, its recipe is only told, so that a
/// scroll lost unread doesn't stop them. A recipe already in the book isn't
/// given, and either way its reading counts as done.
fn hand_out(
    client: &mut Client,
    world: &mut ServerWorld,
    quest: shared::tutorial::InnQuest,
    occupation: Occupation,
) {
    let Some(handout) = quest.chapter().handout.filter(|h| h.by == occupation) else {
        return;
    };
    let handed_out = &mut client.inn.tutorial.saved.handed_out;
    let given = handed_out.contains(&quest);
    if !given {
        handed_out.push(quest);
    }
    let (mut known, mut told) = (Vec::new(), false);
    for gift in &handout.gifts {
        if let Gift::Recipe(dish) = gift {
            let form = RecipeForm::cooking(dish.clone());
            let new = given && client.sheet.book.learn(&form, false);
            told |= new;
            if new || client.sheet.book.knows(&form) {
                known.push(dish.clone());
                continue;
            }
        }
        if given {
            continue;
        }
        for item in gift_items(gift, client.inventory.creature, world.made_now()) {
            if let Err(item) = client
                .inventory
                .give(item, world.stacks, &mut crate::ids::new_id)
            {
                crate::ground::put_down(client, world, item);
                client.ground_told.again = true;
            }
        }
    }
    client.unsaved = true;
    client.update_speed(world.action_clock.ticks());
    client.send_inventory();
    if told {
        client.send_sheet(world.action_clock.ticks());
    }
    for dish in known {
        super::deed(client, Deed::ReadRecipe(dish));
    }
}
