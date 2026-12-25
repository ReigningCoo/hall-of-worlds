//! Short notices at the top middle of the window that go by themselves (a
//! snackbar): for now "Found" when the player finds a poi in the wilderness.
//! See `docs/context/client/notices.md`.

use bevy::prelude::*;
use shared::item::ItemKind;
use shared::lang::{Args, Lang};
use shared::protocol::{
    Alchemised, InnNews, Landed, PickNews, QuestNews, QuestRefusal, ServerMessage,
};
use shared::sheet::Sheet;

use crate::character::CharacterSheet;
use crate::common::{HerbTable, ProgressStack, SoundCue, Wording, fungus_key_name, words};
use crate::connection::FromServer;
use crate::dom::{Dom, Template, document, top_strip};
use crate::html;
use crate::quests::or_partly;

mod broken;
mod gates;
mod traps;

pub use traps::Notify;

/// How long a notice shows, in seconds.
const SHOWN_FOR: f32 = 4.0;

/// Notices.
pub struct NoticesPlugin;

impl Plugin for NoticesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shown>()
            .add_message::<Notify>()
            .add_message::<SoundCue>()
            .add_systems(Startup, spawn_notice)
            .add_systems(Update, (broken::tell_broken, show_notices, below_bars));
    }
}

/// The notice: a panel in the middle of a row across the window, under the
/// bar of timed effects (`effect_bar`) and any progress bars (`progress`).
/// The pointer is never on it (`inert`).
static NOTICES: Template = html!(
    "notices",
    r#"
<form id="notices">
  <div id="row" top="72" left="0" right="0" align="center" inert hidden>
    <panel id="notice"><p id="words" class="medium"/></panel>
  </div>
</form>
"#
);

/// Where the row's top is with no progress bars, under the bar of timed effects.
const TOP: f32 = 72.0;

/// Keeps the notice below the progress bars, sliding with them.
fn below_bars(stack: Res<ProgressStack>, mut dom: Dom) {
    if stack.is_changed() {
        dom.set("notices/row", "top", &(TOP + stack.0).to_string());
    }
}

/// How long the notice showing has left, in seconds (0: none).
#[derive(Resource, Default)]
struct Shown(f32);

fn spawn_notice(mut commands: Commands) {
    // Along the top of the window, for the row to be placed from.
    commands.spawn(document(&NOTICES)).insert(top_strip());
}

/// What a found poi's notice says.
fn found(kind: shared::poi::PoiKind) -> String {
    format!("Found: {}", words(&format!("{kind:?}")))
}

/// So many of a plant picked: "Picked 3 × Mesquite pod", its name as it is
/// everywhere else, never made a plural.
fn picked_so_many(count: u32, name: &str) -> String {
    match count {
        1 => format!("Picked {name}"),
        count => format!("Picked {count} × {name}"),
    }
}

/// What a harvest says: "Picked 3 × Roseroot" (picking teaches the name).
fn picked(count: u32, herb: &str, table: &HerbTable) -> String {
    let name = table.0.get(herb).map_or(herb, |def| &def.name);
    picked_so_many(count, name)
}

/// What picking a fungus says: "Picked 2 × Unknown mushroom", or with its name
/// when known ("Picked 2 × Chanterelle"), saying so when picking taught it (the
/// sheet that knows it may come after this).
fn picked_fungus(key: &str, count: u32, named: bool, (sheet, lang): (&Sheet, &Lang)) -> String {
    let def = shared::fungus::Fungi::built_in().get(key);
    match def.filter(|_| named) {
        Some(def) => format!("{}, and learned its name", picked_so_many(count, &def.name)),
        None => picked_so_many(count, &fungus_key_name(key, &sheet.fungi, lang)),
    }
}

/// What a door found locked says.
const LOCKED: &str = "Locked";

/// Abandon refused in a fight in the quest's own dungeon.
fn cant_abandon(lang: &Lang) -> String {
    or_partly(lang.render("refused-fighting", &Args::new()))
}

/// Shows a notice when the server says something worth one, the newest in
/// place of any showing, and hides it after `SHOWN_FOR`.
fn show_notices(
    (mut from_server, mut notify): (MessageReader<FromServer>, MessageReader<Notify>),
    (time, mut cues): (Res<Time>, MessageWriter<SoundCue>),
    mut shown: ResMut<Shown>,
    mut dom: Dom,
    mut showing: Local<bool>,
    table: Res<HerbTable>,
    (sheet, wording): (Res<CharacterSheet>, Res<Wording>),
) {
    let asked = notify.read().map(|Notify(words)| words.clone());
    for words in asked.chain(from_server.read().filter_map(|FromServer(message)| {
        Some(match message {
            &ServerMessage::PoiFound { kind } => found(kind),
            ServerMessage::DoorRefused { locked: true, .. } => LOCKED.to_owned(),
            ServerMessage::Pick(PickNews::Picked { herb, count, .. }) => {
                picked(*count, herb, &table)
            }
            ServerMessage::Pick(PickNews::PickedFruit { fruit, count, .. }) => {
                let fruits = shared::fruit::Fruits::built_in();
                let name = fruits.get(fruit).map_or(fruit.as_str(), |def| &def.name);
                picked_so_many(*count, name)
            }
            ServerMessage::Pick(PickNews::PickedVegetable {
                vegetable, count, ..
            }) => {
                let vegetables = shared::vegetable::Vegetables::built_in();
                let name = (vegetables.get(vegetable)).map_or(vegetable.as_str(), |def| &def.name);
                picked_so_many(*count, name)
            }
            ServerMessage::Pick(PickNews::PickedFungus {
                fungus,
                count,
                named,
                ..
            }) => picked_fungus(fungus, *count, *named, (&sheet.0, &wording.0)),
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Alchemy { made, salt, left },
                ..
            } => alchemised(*made, *salt, *left),
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Juiced(ml),
                ..
            } => format!("Pressed {ml} ml of juice"),
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Fermented { days },
                ..
            } => fermenting(*days),
            ServerMessage::Gates(news) => gates::gate_words(news)?,
            ServerMessage::Quest(QuestNews::Inn(InnNews::Began(quest))) => {
                gates::began_words(&wording.0, *quest)
            }
            ServerMessage::Quest(QuestNews::Refused {
                why: QuestRefusal::Fighting,
                ..
            }) => cant_abandon(&wording.0),
            ServerMessage::VinegarSoon(cask) => format!("{cask} turns to vinegar soon"),
            // Shields plan PR 4: a shot stopped by a shield.
            ServerMessage::AbilityLanded {
                who: Some(_),
                landed: Landed::Blocked,
                ..
            } => "Your shield stopped it".to_owned(),
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Blocked,
                ..
            } => "Stopped by a shield".to_owned(),
            // Companions plan PR 8: what came of offering food to tame.
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Tamed(taming),
                ..
            } => (wording.0.render(taming.key(), &Args::new()))
                .unwrap_or_else(|_| taming.key().to_owned()),
            ServerMessage::AbilityLanded {
                who: None, landed, ..
            } => traps::trap_words(landed)?,
            _ => return None,
        })
    })) {
        dom.set_text("notices/words", words);
        shown.0 = SHOWN_FOR;
        cues.write(SoundCue::plain("ui.notice"));
    }
    if shown.0 > 0.0 {
        shown.0 -= time.delta_secs();
    }
    let now = shown.0 > 0.0;
    if *showing != now {
        *showing = now;
        dom.set_flag("notices/row", "hidden", !now);
    }
}

/// What a run of Alchemy made: "Made 2 Rare potions", that it failed or came to
/// nothing (the ingredients are gone all the same), any Salt left behind, and
/// the runs left.
fn alchemised(made: Alchemised, salt: u32, left: u32) -> String {
    let made = match made {
        Alchemised::Failed => "The process failed".to_owned(),
        Alchemised::Nothing => "The mix came to nothing".to_owned(),
        Alchemised::Made {
            kind: ItemKind::Bottle,
            count,
            quality,
        } => match count {
            1 => format!("Made a {quality:?} potion"),
            count => format!("Made {count} {quality:?} potions"),
        },
        Alchemised::Made { kind, quality, .. } => format!("Made {quality:?} {}", kind.def().name),
        Alchemised::Alcohol { count: 1 } => "Made a bottle of pure alcohol".to_owned(),
        Alchemised::Alcohol { count } => format!("Made {count} bottles of pure alcohol"),
        Alchemised::Water { count: 1 } => "Filtered a bottle of Water".to_owned(),
        Alchemised::Water { count } => format!("Filtered {count} bottles of Water"),
    };
    let made = match salt {
        0 => made,
        salt => format!("{made}, and {salt} Salt"),
    };
    match left {
        0 => made,
        1 => format!("{made}: 1 more to go"),
        left => format!("{made}: {left} more to go"),
    }
}

/// A cask set fermenting: "Fermenting: ready in 36 days".
fn fermenting(days: u32) -> String {
    match days {
        1 => "Fermenting: ready in a day".to_owned(),
        days => format!("Fermenting: ready in {days} days"),
    }
}

#[cfg(test)]
mod tests;
