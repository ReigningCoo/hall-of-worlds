use super::super::{Site, UNWORKSHOPPED_TOWN_VERSION};
use super::*;
use crate::poi::PoiKind;
use crate::rng::Seed;

fn count(kind: PoiKind, building: BuildingKind) -> (usize, usize) {
    let mut with = 0;
    let mut most = 0;
    for n in 0..12 {
        let site = Site::new(kind, Seed::new(n * 977 + 13)).level(0);
        let here = (site.buildings.iter())
            .filter(|b| b.look.kind == building)
            .count();
        with += usize::from(here > 0);
        most = most.max(here);
    }
    (with, most)
}

/// Hamlets have no potter, villages mostly one; glassworks only in towns
/// and cities; never more than one of each.
#[test]
fn potters_and_glassworks_by_size() {
    assert_eq!(count(PoiKind::Hamlet, BuildingKind::Potter).0, 0);
    assert_eq!(count(PoiKind::Village, BuildingKind::Glassworks).0, 0);
    for kind in [PoiKind::Village, PoiKind::Town, PoiKind::City] {
        let (with, most) = count(kind, BuildingKind::Potter);
        assert!(with >= 6 && most == 1, "{kind:?}: {with} potters");
    }
    for kind in [PoiKind::Town, PoiKind::City] {
        let (with, most) = count(kind, BuildingKind::Glassworks);
        assert!(with >= 6 && most == 1, "{kind:?}: {with} glassworks");
    }
}

/// They come after every other building, so the rest keep their ids.
#[test]
fn workshops_come_last() {
    let site = Site::new(PoiKind::City, Seed::new(5)).level(0);
    let kinds: Vec<_> = site.buildings.iter().map(|b| b.look.kind).collect();
    let first = kinds
        .iter()
        .position(|kind| matches!(kind, BuildingKind::Potter | BuildingKind::Glassworks));
    if let Some(first) = first {
        assert!(
            kinds[first..]
                .iter()
                .all(|kind| matches!(kind, BuildingKind::Potter | BuildingKind::Glassworks))
        );
    }
}

fn is_workshop(kind: BuildingKind) -> bool {
    matches!(kind, BuildingKind::Potter | BuildingKind::Glassworks)
}

/// Everything else is as the town was before them: the same buildings with
/// the same ids, and the same cells but theirs and their doors' fronts and
/// the yards (which come after).
#[test]
fn workshops_move_nothing_else() {
    for kind in [PoiKind::Village, PoiKind::Town, PoiKind::City] {
        for n in 0..8 {
            let seed = Seed::new(n * 977 + 13);
            let site = Site::new(kind, seed).level(0);
            let old = Site::with_version(kind, seed, UNWORKSHOPPED_TOWN_VERSION)
                .expect("saved towns still run")
                .level(0);
            let others = (site.buildings.iter())
                .filter(|b| !is_workshop(b.look.kind))
                .count();
            assert_eq!(&site.buildings[..others], &old.buildings[..]);
            let (x0, y0, width, height) = old.level.bounds();
            for y in y0..y0 + height {
                for x in x0..x0 + width {
                    let ours = (site.buildings.iter())
                        .filter(|b| is_workshop(b.look.kind))
                        .any(|b| site.level.room(x, y) == Some(crate::dungeon::RoomId(b.look.id)));
                    let pen = [&site, &old].iter().any(|level| {
                        level.fields.iter().any(|f| {
                            let r = f.rect;
                            (r.x - 1..=r.x + r.width).contains(&x)
                                && (r.y - 1..=r.y + r.height).contains(&y)
                        })
                    });
                    if !ours && !pen {
                        assert_eq!(site.level.cell(x, y), old.level.cell(x, y), "{kind:?}");
                    }
                }
            }
        }
    }
}
