//! Sheets of every people's model (`docs/context/client/models-howto.md` says how to take
//! them): a people a picture, bare in the first row, then in each of a few sets of
//! clothes and armour, seen from the places animals' sheets are (`sheets/raster.rs`).

use std::path::PathBuf;

use shared::body::{Hair, Layout};
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::livestock::Stage;
use shared::sheet::Appearance;
use shared::wear::WornLook;

use super::animal_sheets;
use super::sheets::{Rows, chosen, drawn, fingerprints, numbers, on, raster::Shown, save_all};
use crate::item_art::{Look, character_look_at};

mod ends;
pub(in crate::item_art) mod heads;
pub(in crate::item_art) mod sets;

/// Whether this body wears things: a people's, or a taur's upper one.
pub(in crate::item_art) fn is_people(kind: CreatureKind) -> bool {
    Layout::of(kind).is_some_and(|layout| layout.worn_frame().is_some())
}

/// A man of a people wearing these.
pub(super) fn look_of(kind: CreatureKind, worn: &[WornLook]) -> Look {
    look_as(kind, Gender::Male, worn)
}

pub(in crate::item_art) fn look_as(kind: CreatureKind, gender: Gender, worn: &[WornLook]) -> Look {
    let looks = Appearance::default();
    // Gloves made for its own hands.
    let fingers = kind.def().fingers();
    let worn: Vec<WornLook> = (worn.iter().cloned())
        .map(|worn| WornLook { fingers, ..worn })
        .collect();
    character_look_at(kind, gender, Stage::Adult, &looks, &worn).expect("a people")
}

/// A people bare, a man and a woman, then in every set of what is being looked at.
fn rows(kind: CreatureKind, shown: Shown) -> Vec<(String, Look)> {
    let dressed = match on("HOW_DEBUG_SHEETS_WOMEN") {
        true => Gender::Female,
        false => Gender::Male,
    };
    let look = |worn: &[_]| look_as(kind, dressed, worn);
    let mut rows = vec![
        ("Bare".to_string(), look_of(kind, &[])),
        ("Bare woman".to_string(), look_as(kind, Gender::Female, &[])),
    ];
    if on("HOW_DEBUG_SHEETS_BARE") {
        return rows;
    }
    if shown == Shown::Head {
        return heads(kind);
    }
    let sets = match shown {
        Shown::Hands => ends::hands(),
        Shown::Feet => ends::feet(),
        _ => sets::all(),
    };
    rows.extend((sets.into_iter()).map(|(name, set)| (name, look(&set))));
    rows
}

/// A people's head with every sort of hair and beard, a man's and a woman's bald, then in
/// everything there is for a head (`HOW_DEBUG_SHEETS_WORN=true` for those alone).
fn heads(kind: CreatureKind) -> Vec<(String, Look)> {
    let hair = match on("HOW_DEBUG_SHEETS_WORN") {
        true => Vec::new(),
        false => heads::hair(),
    };
    (hair.into_iter().chain(heads::worn_on_heads()))
        .map(|(name, hair, worn)| (name, with_hair(look_of(kind, &worn), hair)))
        .collect()
}

/// The same look with this hair, if any is given.
pub(super) fn with_hair(mut look: Look, styled: Option<Hair>) -> Look {
    if let (Look::Character { hair, .. }, Some(styled)) = (&mut look, styled) {
        *hair = styled;
    }
    look
}

/// Draws a sheet of each people into the folder `HOW_DEBUG_SHEETS`, with the same
/// `_ONLY`, `_LEGS` and `_HEADS` as animals' and close up on the trunk with
/// `HOW_DEBUG_SHEETS_TRUNK=true`, on the hands or the feet, holding and wearing other
/// things, with `HOW_DEBUG_SHEETS_HANDS=true` or `_FEET=true`, only bare with
/// `HOW_DEBUG_SHEETS_BARE=true`, of heads only covered ones with
/// `HOW_DEBUG_SHEETS_WORN=true`, of dressed ones women with
/// `HOW_DEBUG_SHEETS_WOMEN=true`, their arms raised this many radians with
/// `HOW_DEBUG_SHEETS_REACHING`; `numbers.txt` as theirs; and `others.txt`, a number for
/// every other body's meshes.
#[test]
#[ignore = "draws pictures for people to look at"]
fn draw_people_sheets() {
    let folder = PathBuf::from(std::env::var("HOW_DEBUG_SHEETS").expect("HOW_DEBUG_SHEETS"));
    std::fs::create_dir_all(&folder).expect("the folder");
    let shown = match () {
        _ if on("HOW_DEBUG_SHEETS_LEGS") => Shown::Legs,
        _ if on("HOW_DEBUG_SHEETS_HEADS") => Shown::Head,
        _ if on("HOW_DEBUG_SHEETS_TRUNK") => Shown::Trunk,
        _ if on("HOW_DEBUG_SHEETS_HANDS") => Shown::Hands,
        _ if on("HOW_DEBUG_SHEETS_FEET") => Shown::Feet,
        _ => Shown::Whole,
    };
    let peoples: Vec<Rows> = drawn()
        .filter(|kind| is_people(*kind) && chosen(*kind))
        .map(|kind| (kind, rows(kind, shown)))
        .collect();
    std::fs::write(folder.join("numbers.txt"), numbers(&peoples)).expect("written");
    let others = drawn().filter(|kind| !is_people(*kind));
    let others = fingerprints(others.map(|kind| (kind, animal_sheets::rows(kind, false))));
    std::fs::write(folder.join("others.txt"), others).expect("written");
    save_all(&peoples, shown, &folder);
}
