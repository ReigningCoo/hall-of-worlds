//! Opening an item's popup once the pointer rests on it, keeping it while the
//! pointer is on the item, and replacing it with another item's.

use bevy::prelude::*;
use shared::alchemy::Known;
use shared::id::Id;
use shared::item::Item;

use super::coating::coating_lines;
use super::fungus::fungus_words;
use super::herb::herb_words;
use super::keys::key_lines;
use super::knowledge::knowledge_lines;
use super::mixture::mixture_words;
use super::needs::Viewer;
use super::show::{ITEM_POPUP, KeyWords, fill};
use crate::character::{CharacterSheet, WithBonuses};
use crate::common::{AccountRole, CurrentWorld, HerbTable, PlayerSize, Wording, rune_picture};
use crate::dom::{
    DocumentOf, Dom, HeldObject, KeptOpen, Pictures, Popup, UiEvent, UiValue, document,
};
use crate::inventory::Carried;
use crate::widgets::{INK, PointedItem, UiId};

/// How long the pointer rests on an item before its popup opens, by the real
/// clock: long enough not to flash one open for every item passed over.
pub(super) const REST: f32 = 0.15;
/// How far from the pointer the popup's corner goes, so as not to cover it.
pub(super) const OFFSET: Vec2 = Vec2::new(16.0, 16.0);

/// The form every item popup's ids are in, as `item_popup#<id>/…`.
pub(super) const FORM: &str = "item_popup";

/// The popups open, and the item the pointer has rested on and since when.
#[derive(Resource, Default)]
pub(super) struct ItemPopups {
    pub(super) open: Vec<OpenPopup>,
    resting: Option<(Id, f32)>,
    /// Items examined from the menu of choices: their popups open without
    /// waiting and are locked once built (`examine.rs`).
    pub(super) examined: Vec<Id>,
}

pub(super) struct OpenPopup {
    /// The item's id, which tells its ids apart.
    pub(super) of: Id,
    pub(super) document: Entity,
    pub(super) item: Item,
    /// Its name, when not the item's own: a herb's as known.
    pub(super) name: Option<String>,
    /// How many times longer it lasts for where it is carried
    /// (`Inventory::kept_times_of`).
    pub(super) kept: u64,
}

/// A popup's box, by the id of the item it is about.
pub(super) fn box_id(of: Id) -> UiId {
    UiId::of(FORM, of, "box")
}

/// Despawns each popup that says it closed.
pub(super) fn forget_closed(
    mut events: MessageReader<UiEvent>,
    mut popups: ResMut<ItemPopups>,
    mut commands: Commands,
) {
    for event in events.read() {
        if event.value != UiValue::Closed || event.id.parts().0 != FORM {
            continue;
        }
        let Some(of) = event.id.which() else {
            continue;
        };
        popups.open.retain(|open| {
            let closed = open.of == of;
            if closed {
                commands.entity(open.document).try_despawn();
            }
            !closed
        });
    }
}

/// Follows what the pointer is on (`PointedItem`): keeps the popup about it
/// open, or opens one once it has rested there, in place of any not locked.
#[allow(clippy::too_many_arguments)]
pub(super) fn follow_pointed(
    mut pointed: ResMut<PointedItem>,
    held: Res<HeldObject>,
    time: Res<Time<Real>>,
    mut popups: ResMut<ItemPopups>,
    locks: Query<(&Popup, &UiId)>,
    mut kept: ResMut<KeptOpen>,
    (mut dom, wording, herbs): (Dom, Res<Wording>, Res<HerbTable>),
    (sheet, told, carried): (Res<CharacterSheet>, Res<WithBonuses>, Res<Carried>),
    (size, role): (Res<PlayerSize>, Res<AccountRole>),
    (world, mut images, mut pictures): (
        Option<Res<CurrentWorld>>,
        ResMut<Assets<Image>>,
        ResMut<Pictures>,
    ),
    mut commands: Commands,
) {
    let pointed = pointed.0.take().filter(|_| held.thing().is_none());
    let Some(pointed) = pointed else {
        popups.resting = None;
        return;
    };
    let of = pointed.item.id;
    if popups.open.iter().any(|open| open.of == of) {
        kept.0.push(box_id(of));
        popups.resting = None;
        return;
    }
    let now = time.elapsed_secs();
    let since = match popups.resting {
        Some((was, since)) if was == of => since,
        _ => {
            popups.resting = Some((of, now));
            now
        }
    };
    if now - since < REST && !popups.examined.contains(&of) {
        return;
    }
    popups.resting = None;
    // Only one about what the pointer rests on: locked ones stay.
    let locked = |of: Id| {
        let id = box_id(of);
        locks.iter().any(|(popup, at)| *at == id && popup.locked)
    };
    popups.open.retain(|open| {
        let stays = locked(open.of);
        if !stays {
            commands.entity(open.document).try_despawn();
        }
        stays
    });
    let document = commands.spawn((document(&ITEM_POPUP), DocumentOf(of))).id();
    // Requirements are checked against the player's own attributes with
    // effects, once the server has said what they are.
    let attributes = told.0.is_some().then(|| sheet.0.attributes_without_worn(0));
    let viewer = attributes.as_ref().map(|attributes| Viewer {
        attributes,
        kind: carried.0.creature,
    });
    let (key_said, runes) = key_lines(&pointed.item, &wording.0, world.map(|world| world.id));
    // What it teaches, first: "Known" or "Not known" (a recipe scroll's).
    let mut lines = knowledge_lines(&pointed.item, &sheet.0, &wording.0);
    lines.extend(key_said);
    let runes = runes.map(|code| {
        let name = format!("planet-runes-{code}");
        if !pictures.has(&name) {
            pictures.name(name.clone(), images.add(rune_picture(code, INK)));
        }
        name
    });
    let herb = herb_words(&pointed.item, &herbs.0, &sheet.0.herbs, &wording.0)
        .or_else(|| fungus_words(&pointed.item, &sheet.0.fungi, &wording.0))
        .or_else(|| {
            let known = Known {
                herbs: &sheet.0.herbs,
                fungi: &sheet.0.fungi,
            };
            mixture_words(&pointed.item, known, &herbs.0, &wording.0)
        });
    let known = Known {
        herbs: &sheet.0.herbs,
        fungi: &sheet.0.fungi,
    };
    let coating = coating_lines(&pointed.item, known, &herbs.0, &wording.0);
    let name = herb.as_ref().map(|herb| herb.name.clone());
    // A weapon's damage goes by the viewer's strength with every bonus, as
    // the server last said, else their own.
    let strength = told
        .0
        .map_or(sheet.0.attributes.strength, |with| with.strength);
    // Staff with any debug tool see the item's id, to copy.
    let staff = role.powers.debug_tools().next().is_some();
    fill(
        &mut dom,
        of,
        &pointed,
        (pointed.at + OFFSET).round(),
        (&wording.0, viewer, size.0, &carried.0.worn, strength),
        (
            KeyWords {
                lines,
                runes,
                coating,
            },
            herb,
            staff,
        ),
    );
    kept.0.push(box_id(of));
    popups.open.push(OpenPopup {
        of,
        document,
        kept: carried.0.kept_times_of(of),
        item: pointed.item,
        name,
    });
}
