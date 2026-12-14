use super::*;
use crate::poi::PoiKind;
use crate::site::{PoiLook, Site, leads_out};

#[test]
fn camps_have_tents_round_a_clear_fire_and_can_be_walked_round() {
    for n in 0..60 {
        let seed = Seed::new(n * 31 + 7);
        let site = Site::new(PoiKind::BanditCamp, seed);
        assert_eq!(site.levels(), 1);
        let ground = site.level(0);
        let level = &ground.level;
        let fire = site.camp_fire().expect("a camp has a fire");
        let entrance = ground.entrance.unwrap();
        assert!(leads_out(level, entrance.0, entrance.1));
        assert!(
            super::super::grid::all_reached(level, &[entrance]),
            "seed {n}"
        );
        // The fire on bare ground, with nothing in its way.
        assert_eq!(level.cell(fire.0, fire.1), Cell::Ground);
        for dy in -FIRE_CLEAR..=FIRE_CLEAR {
            for dx in -FIRE_CLEAR..=FIRE_CLEAR {
                let (x, y) = (fire.0 + dx, fire.1 + dy);
                assert_eq!(level.cell(x, y), Cell::Ground, "seed {n}");
                assert!(level.furniture_at(x, y).is_none(), "seed {n}");
            }
        }
        let tents = match PoiLook::of(PoiKind::BanditCamp, seed, false, [false; 4]) {
            PoiLook::BanditCamp { tents } => tents,
            other => panic!("{other:?}"),
        };
        assert!(tents >= 2, "seed {n}: {tents} tents");
        let (_, _, width, height) = level.bounds();
        let cells = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
        let doors = cells
            .clone()
            .filter(|&(x, y)| level.cell(x, y) == Cell::Door);
        assert_eq!(doors.count(), tents as usize, "seed {n}: a door a tent");
        let piles = cells.filter(|&(x, y)| level.furniture_at(x, y).is_some());
        assert!(piles.count() >= 2, "seed {n}: few crates and sacks");
    }
}
