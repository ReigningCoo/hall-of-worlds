//! Why something didn't go on (owner, 2026-11-07): a red line under the clothes,
//! while something held over them can't go on, and for a few seconds after a drop
//! there is refused, here or by the server (`ServerMessage::NotWorn`).

use bevy::prelude::*;
use shared::bonus::{food, may_eat};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{Inventory, Item, StackLimits};
use shared::lang::{Args, Lang};
use shared::wear::{Fit, WearAt, WearRefused};

use super::bag_slots::{belt_refusal, check_place, explain_move, lift_refused};
use super::hold::Target;
use super::strength_room::StrengthRoom;
use super::{Carried, Holding};
use crate::common::{GROUND, GodMode, Wording, kinds_words};
use crate::widgets::{TextSize, WARNING_TEXT};

/// How long a refusal stays said, in seconds.
const SHOWN_FOR: f64 = 4.0;
/// As wide as the clothes, so the words wrap under them.
const WIDTH: f32 = 300.0;

/// The last refusal, and until when it is said.
#[derive(Resource, Default)]
pub(super) struct WearNote {
    words: String,
    until: f64,
}

impl WearNote {
    /// Says why, from now.
    pub(super) fn say(&mut self, why: WearRefused, carried: &Inventory, now: f64) {
        self.say_words(explain(why, carried), now);
    }

    /// Says this, from now.
    pub(super) fn say_words(&mut self, words: String, now: f64) {
        self.words = words;
        self.until = now + SHOWN_FOR;
    }
}

/// The line under the clothes.
#[derive(Component)]
pub(super) struct WearNoteText;

pub(super) fn wear_note() -> impl Bundle {
    (
        WearNoteText,
        Text::default(),
        TextSize::Small.font(),
        TextColor(WARNING_TEXT),
        Node {
            max_width: px(WIDTH),
            ..default()
        },
    )
}

/// What putting this on `at` would come to, by the server's rule: what is in
/// its way comes off. `new` for something not carried (from the ground).
pub(super) fn try_wearing(
    carried: &Inventory,
    (id, new): (Id, Option<&Item>),
    at: WearAt,
    god: bool,
    limits: StackLimits,
) -> Result<Fit, WearRefused> {
    let mut copy = carried.clone();
    let swapped = match new {
        Some(item) => copy.wear_new_swapping_at(item.top().clone(), at, god, limits),
        None => copy.wear_swapping_at(id, at, god, limits),
    };
    swapped.map(|swapped| swapped.fit)
}

/// Says why, while something held is over the clothes and can't go on, or the
/// last refusal for a while after.
pub(super) fn show_wear_note(
    time: Res<Time<Real>>,
    holding: Res<Holding>,
    carried: Res<Carried>,
    god: Res<GodMode>,
    stacks: Res<super::Stacks>,
    (note, wording, strength): (Res<WearNote>, Res<Wording>, Res<StrengthRoom>),
    mut texts: Query<&mut Text, With<WearNoteText>>,
) {
    let at = match holding.aim {
        Some(Target::Body { allowed: false, at }) => Some(at),
        _ => None,
    };
    let aiming = (at.zip(holding.held)).and_then(|(at, held)| {
        let new = holding
            .stock
            .as_ref()
            .filter(|(with, _)| *with == GROUND)
            .map(|(_, item)| item);
        let refused = new.or_else(|| carried.0.find(held.item.id));
        let eater = carried.0.creature;
        if let Some(why) = refused.and_then(|item| refusal(item, eater, &wording.0)) {
            return Some(why);
        }
        if new.is_none()
            && let Some(why) = belt_refusal(&carried.0, held.item.id)
        {
            // A belt item with no room on the belt.
            return Some(explain_move(why));
        }
        let tried = try_wearing(&carried.0, (held.item.id, new), at, god.0, stacks.0);
        tried.err().map(|why| explain(why, &carried.0))
    });
    let aiming = slot_refusal(&holding, &carried.0, &strength).or(aiming);
    let words = match aiming {
        Some(why) => why,
        None if time.elapsed_secs_f64() < note.until => note.words.clone(),
        None => String::new(),
    };
    for mut text in &mut texts {
        if text.0 != words {
            text.0 = words.clone();
        }
    }
}

/// Why what is held can't be tied to the bag slot it is over, or can't leave
/// where it is for the bag slots' sake (a tied bag, or the belt), or for the
/// room its Strength gives (`strength_room`).
fn slot_refusal(holding: &Holding, carried: &Inventory, strength: &StrengthRoom) -> Option<String> {
    let id = holding.held.filter(|_| holding.stock.is_none())?.item.id;
    let why = match holding.aim? {
        Target::BagSlot {
            slot,
            allowed: false,
        } => check_place(carried, id, slot).err(),
        aim => lift_refused(carried, id, aim).or_else(|| strength.refused(carried, id, aim)),
    };
    why.map(explain_move)
}

/// Why a creature of kind `eater` may not eat this (its top one), if it is
/// food refused to its kind (`bonus::may_eat`), as the server will refuse it:
/// "Only dwarves can eat that."
pub(super) fn refusal(item: &Item, eater: CreatureKind, lang: &Lang) -> Option<String> {
    let kind = item.top().kind;
    let food = food(kind).filter(|_| !may_eat(kind, eater))?;
    let args = Args::new().text("kinds", kinds_words(food.kinds, lang));
    let words = lang.render("item-refused", &args);
    Some(words.unwrap_or_else(|error| error.text))
}

/// The words for a refusal, naming what is in the way.
pub(super) fn explain(why: WearRefused, carried: &Inventory) -> String {
    let name = |id| {
        carried
            .find(id)
            .map_or_else(|| "something".to_owned(), |item: &Item| item.name())
    };
    match why {
        WearRefused::NoSuchItem => "It isn't carried.".into(),
        WearRefused::AlreadyWorn => "It is on already.".into(),
        WearRefused::NotClothing => "That can't be worn.".into(),
        WearRefused::WrongBody(location) => format!("It doesn't go on your {location:?}."),
        WearRefused::WrongSize => "It doesn't fit you.".into(),
        WearRefused::WrongFingers => "It is made for another number of fingers.".into(),
        WearRefused::Clash(id) => format!("{} is in the way.", name(id)),
        WearRefused::Stuck(id) => format!("{} won't come off.", name(id)),
        WearRefused::NoRoom(id) => format!("No room to take off {}.", name(id)),
        WearRefused::BagsTied => "The bags tied to your belt need its slots.".into(),
        WearRefused::NotOnBack => "Only round, kite and tower shields go on the back.".into(),
    }
}
