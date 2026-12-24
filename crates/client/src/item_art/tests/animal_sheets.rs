//! Sheets of every four-legged animal's model, for comparing before and after a
//! change (`docs/context/client/models-howto.md` says how to take them): an animal a
//! picture, a row for each sex and stage of its life that looks different, seen from
//! the same places every time and at two moments of its walk. Drawn from the meshes
//! the game is given, by a small drawing of its own (`raster`), so no window or
//! graphics card is needed.

use std::path::PathBuf;

use shared::behaviour::Caste;
use shared::body::{Layout, Role};
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::livestock::Stage;
use shared::material::Material;
use shared::sheet::{Appearance, Marks};
use shared::tack::{Tack, TackForm, may_wear};

use super::sheets::{Rows, chosen, drawn, fingerprints, numbers, on, raster::Shown, save_all};
use crate::item_art::{Look, character_look_at};

/// Whether this body is one of the four-legged animals these sheets are about.
pub(super) fn is_animal(layout: &Layout) -> bool {
    !layout.parts.sprawl && layout.limbs().any(|limb| limb.role == Role::Foreleg)
}

/// Each look worth a row, with its name; tack on what isn't one of these animals too
/// with `others`.
pub(super) fn rows(kind: CreatureKind, others: bool) -> Vec<(String, Look)> {
    let mut rows: Vec<(String, Look)> = Vec::new();
    for stage in [Stage::Adult, Stage::Juvenile, Stage::Young] {
        for gender in [Gender::Male, Gender::Female, Gender::Neutral] {
            let looks = Appearance::default();
            let Some(look) = character_look_at(kind, gender, stage, &looks, &[]) else {
                continue;
            };
            if rows.iter().all(|(_, row)| *row != look) {
                rows.push((format!("{stage:?} {gender:?}"), look));
            }
        }
    }
    // A hive's members, each its own shape.
    for caste in Caste::ALL.into_iter().skip(1) {
        let mut looks = Appearance::default();
        caste.show_on(&mut looks);
        let look = character_look_at(kind, Gender::Female, Stage::Adult, &looks, &[]);
        if let Some(look) = look.filter(|look| rows.iter().all(|(_, row)| row != look)) {
            rows.push((format!("{caste:?}"), look));
        }
    }
    // One with a pale belly and patches, for seams at markings' edges.
    let mut marked = rows[0].1.clone();
    if let Look::Body { colours, .. } = &mut marked {
        colours.marks = Some(Marks {
            belly: true,
            patches: Some(3),
            stripes: false,
            ..Marks::brindle([235, 228, 214])
        });
        rows.push(("Marked".to_string(), marked));
    }
    // And in all the tack it may wear, which goes by the trunk's rings and its skin.
    let wearable = [Tack::Saddle, Tack::Belt, Tack::Collar];
    for tack in wearable.into_iter().filter(|tack| may_wear(kind, *tack)) {
        let mut tacked = rows[0].1.clone();
        if let Look::Body {
            tack: worn, layout, ..
        } = &mut tacked
            && (is_animal(layout) || others)
        {
            let leather = Material::BuffLeather;
            *worn = Some(TackForm { tack, leather });
            rows.push((format!("{tack:?}"), tacked));
        }
    }
    rows
}

/// Draws a sheet of each animal into the folder `HOW_DEBUG_SHEETS`, only those named
/// in `HOW_DEBUG_SHEETS_ONLY` (`Pig,Horse`) if it is set, close up on their legs with
/// `HOW_DEBUG_SHEETS_LEGS=true` or on their heads with `HOW_DEBUG_SHEETS_HEADS=true`,
/// only the rows in tack of everything that wears any
/// with `HOW_DEBUG_SHEETS_TACK=true`, and `numbers.txt`: each
/// row's model's triangles and the quickest of a few times building it; and
/// `others.txt`, a number for every other body's meshes, the same as before unless
/// one changed.
#[test]
#[ignore = "draws pictures for people to look at"]
fn draw_animal_sheets() {
    let folder = PathBuf::from(std::env::var("HOW_DEBUG_SHEETS").expect("HOW_DEBUG_SHEETS"));
    std::fs::create_dir_all(&folder).expect("the folder");
    let tack = on("HOW_DEBUG_SHEETS_TACK");
    let shown = match () {
        _ if on("HOW_DEBUG_SHEETS_LEGS") => Shown::Legs,
        _ if on("HOW_DEBUG_SHEETS_HEADS") => Shown::Head,
        _ => Shown::Whole,
    };
    let rows = |kind| {
        let mut rows = rows(kind, tack);
        rows.retain(|(_, look)| !tack || matches!(look, Look::Body { tack: Some(_), .. }));
        rows
    };
    let animals: Vec<Rows> = CreatureKind::ALL
        .into_iter()
        .filter(|kind| match tack {
            true => may_wear(*kind, Tack::Collar),
            false => Layout::of(*kind).is_some_and(|layout| is_animal(&layout)),
        })
        .filter(|kind| chosen(*kind))
        .map(|kind| (kind, rows(kind)))
        .collect();
    std::fs::write(folder.join("numbers.txt"), numbers(&animals)).expect("written");
    std::fs::write(folder.join("others.txt"), others()).expect("written");
    save_all(&animals, shown, &folder);
}

/// A line for each look of each body that isn't one of these animals.
fn others() -> String {
    let others = drawn().filter(|kind| Layout::of(*kind).is_none_or(|layout| !is_animal(&layout)));
    fingerprints(others.map(|kind| (kind, rows(kind, false))))
}
