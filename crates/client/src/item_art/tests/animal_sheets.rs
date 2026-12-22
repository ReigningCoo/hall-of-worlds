//! Sheets of every four-legged animal's model, for comparing before and after a
//! change (`docs/context/animal-models.md` says how to take them): an animal a
//! picture, a row for each sex and stage of its life that looks different, seen from
//! the same places every time and at two moments of its walk. Drawn from the meshes
//! the game is given, by a small drawing of its own (`raster`), so no window or
//! graphics card is needed.

use std::path::PathBuf;
use std::time::Instant;

use shared::body::{Layout, Role};
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::livestock::Stage;
use shared::material::Material;
use shared::sheet::{Appearance, Marks};
use shared::tack::{Tack, TackForm, may_wear};

use crate::item_art::{Look, character_look_at};

mod model;
mod raster;

use raster::Shown;

/// Whether this body is one of the four-legged animals these sheets are about.
fn is_animal(layout: &Layout) -> bool {
    !layout.parts.sprawl && layout.limbs().any(|limb| limb.role == Role::Foreleg)
}

/// Each look worth a row, with its name; tack on what isn't one of these animals too
/// with `others`.
fn rows(kind: CreatureKind, others: bool) -> Vec<(String, Look)> {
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
    let only = std::env::var("HOW_DEBUG_SHEETS_ONLY").unwrap_or_default();
    let on = |name: &str| std::env::var(name).is_ok_and(|on| on == "true");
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
    let animals: Vec<(CreatureKind, Vec<(String, Look)>)> = CreatureKind::ALL
        .into_iter()
        .filter(|kind| match tack {
            true => may_wear(*kind, Tack::Collar),
            false => Layout::of(*kind).is_some_and(|layout| is_animal(&layout)),
        })
        .filter(|kind| only.is_empty() || only.split(',').any(|name| name == format!("{kind:?}")))
        .map(|kind| (kind, rows(kind)))
        .collect();
    std::fs::write(folder.join("numbers.txt"), numbers(&animals)).expect("written");
    std::fs::write(folder.join("others.txt"), others()).expect("written");
    std::thread::scope(|scope| {
        for animals in animals.chunks(animals.len().div_ceil(6).max(1)) {
            let folder = &folder;
            scope.spawn(move || {
                for (kind, rows) in animals {
                    raster::sheet(rows, shown).save(&folder.join(format!("{kind:?}.png")));
                }
            });
        }
    });
}

/// A line for each row in turn, then the whole.
fn numbers(animals: &[(CreatureKind, Vec<(String, Look)>)]) -> String {
    let mut lines = String::new();
    let (mut every, mut all, mut slowest) = (0.0, 0, 0.0_f32);
    for (kind, rows) in animals {
        for (name, look) in rows {
            let took = (0..3).map(|_| {
                let start = Instant::now();
                std::hint::black_box(model::built(look));
                start.elapsed().as_secs_f32() * 1000.0
            });
            let took = took.fold(f32::MAX, f32::min);
            let count = model::built(look).triangles();
            every += took;
            all += count;
            slowest = slowest.max(took);
            lines += &format!("{kind:?}, {name}: {count} triangles, {took:.2} ms\n");
        }
    }
    lines += &format!("All: {all} triangles, {every:.1} ms, slowest {slowest:.2} ms\n");
    lines
}

/// A line for each body that isn't one of these animals.
fn others() -> String {
    let mut lines = String::new();
    for kind in CreatureKind::ALL {
        if Layout::of(kind).is_none_or(|layout| is_animal(&layout)) {
            continue;
        }
        for (name, look) in rows(kind, false) {
            lines += &format!(
                "{kind:?}, {name}: {:016x}\n",
                model::built(&look).fingerprint()
            );
        }
    }
    lines
}
