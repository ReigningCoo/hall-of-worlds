//! Sheets of every creature that is neither a four-legged animal nor a people (birds,
//! reptiles, fish, oozes, insects), for comparing before and after a change
//! (`docs/context/creature-models.md` says how to take them): a creature a picture, a
//! row for each sex and stage of its life that looks different, one with markings and
//! each piece of tack it may wear, seen from the same places every time.

use std::path::PathBuf;

use shared::body::Layout;
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::livestock::Stage;
use shared::sheet::{Appearance, Trait};

use super::animal_sheets;
use super::people_sheets::is_people;
use super::sheets::{Rows, chosen, drawn, fingerprints, numbers, on, raster::Shown, save_all};
use crate::item_art::{Look, character_look_at};

/// Whether this creature is one of those these sheets are about.
fn is_other(kind: CreatureKind) -> bool {
    !is_people(kind) && Layout::of(kind).is_some_and(|layout| !animal_sheets::is_animal(&layout))
}

/// The first few colours and markings it comes in.
fn colours(kind: CreatureKind) -> Vec<(String, Look)> {
    let mut rows: Vec<(String, Look)> = Vec::new();
    for gender in [Gender::Male, Gender::Female] {
        for choice in 0..4 {
            let mut looks = Appearance::default();
            for look in [Trait::FeatherColour, Trait::CoatColour, Trait::Markings] {
                looks.0.insert(look, choice);
            }
            let look = character_look_at(kind, gender, Stage::Adult, &looks, &[]);
            if let Some(look) = look.filter(|look| rows.iter().all(|(_, row)| row != look)) {
                rows.push((format!("{gender:?} {choice}"), look));
            }
        }
    }
    rows
}

/// Draws a sheet of each into the folder `HOW_DEBUG_SHEETS`, only those named in
/// `HOW_DEBUG_SHEETS_ONLY` (`Crow,Duck`) if it is set, close up on their heads with
/// `HOW_DEBUG_SHEETS_HEADS=true` or in the colours they come in with
/// `HOW_DEBUG_SHEETS_COLOURS=true`; `numbers.txt`: each row's model's triangles and
/// the quickest of a few times building it; and `others.txt`, a number for every look
/// of everything drawn, the same as before unless it changed.
#[test]
#[ignore = "draws pictures for people to look at"]
fn draw_creature_sheets() {
    let folder = PathBuf::from(std::env::var("HOW_DEBUG_SHEETS").expect("HOW_DEBUG_SHEETS"));
    std::fs::create_dir_all(&folder).expect("the folder");
    let shown = match on("HOW_DEBUG_SHEETS_HEADS") {
        true => Shown::Head,
        false => Shown::Creature,
    };
    let creatures: Vec<Rows> = (CreatureKind::ALL.into_iter())
        .filter(|kind| is_other(*kind) && chosen(*kind))
        .map(|kind| match on("HOW_DEBUG_SHEETS_COLOURS") {
            true => (kind, colours(kind)),
            false => (kind, animal_sheets::rows(kind, true)),
        })
        .collect();
    std::fs::write(folder.join("numbers.txt"), numbers(&creatures)).expect("written");
    let all = drawn().map(|kind| (kind, animal_sheets::rows(kind, true)));
    std::fs::write(folder.join("others.txt"), fingerprints(all)).expect("written");
    save_all(&creatures, shown, &folder);
}
