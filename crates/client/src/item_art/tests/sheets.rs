//! What animals' and peoples' sheets share: drawing them (`raster`) and the numbers
//! written beside them.

use std::path::Path;
use std::time::Instant;

use shared::body::Layout;
use shared::creature::CreatureKind;

use crate::item_art::Look;

pub(super) mod model;
pub(super) mod raster;

/// A kind with each look worth a row, with its name.
pub(super) type Rows = (CreatureKind, Vec<(String, Look)>);

/// Whether this environment variable is turned on.
pub(super) fn on(name: &str) -> bool {
    std::env::var(name).is_ok_and(|on| on == "true")
}

/// Whether this kind is one of those asked for: all of them if none is.
pub(super) fn chosen(kind: CreatureKind) -> bool {
    let only = std::env::var("HOW_DEBUG_SHEETS_ONLY").unwrap_or_default();
    only.is_empty() || only.split(',').any(|name| name == format!("{kind:?}"))
}

/// A line for each row in turn, then the whole: its model's triangles and the
/// quickest of a few times building it.
pub(super) fn numbers(kinds: &[Rows]) -> String {
    let mut lines = String::new();
    let (mut every, mut all, mut slowest) = (0.0, 0, 0.0_f32);
    for (kind, rows) in kinds {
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

/// A line for each row of these kinds, with a number for its meshes: the same as
/// before unless one changed.
pub(super) fn fingerprints(kinds: impl Iterator<Item = Rows>) -> String {
    let mut lines = String::new();
    for (kind, rows) in kinds {
        for (name, look) in rows {
            let print = model::built(&look).fingerprint();
            lines += &format!("{kind:?}, {name}: {print:016x}\n");
        }
    }
    lines
}

/// Every kind with a body that is drawn.
pub(super) fn drawn() -> impl Iterator<Item = CreatureKind> {
    (CreatureKind::ALL.into_iter()).filter(|kind| Layout::of(*kind).is_some())
}

/// Draws a sheet of each kind into the folder.
pub(super) fn save_all(kinds: &[Rows], shown: raster::Shown, folder: &Path) {
    std::thread::scope(|scope| {
        for kinds in kinds.chunks(kinds.len().div_ceil(6).max(1)) {
            scope.spawn(move || {
                for (kind, rows) in kinds {
                    raster::sheet(rows, shown).save(&folder.join(format!("{kind:?}.png")));
                }
            });
        }
    });
}
