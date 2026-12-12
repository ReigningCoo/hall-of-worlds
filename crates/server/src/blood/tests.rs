use shared::blood::TICKS_PER_POINT;
use shared::combat::{DamageType, Struck};
use shared::hit_location::PartKind;
use shared::spot::Spot;
use shared::vitals::Points;

use super::BloodPools;
use crate::storage::SiteId;

fn struck(damage: DamageType) -> Option<Struck> {
    Some(Struck {
        part: PartKind::Chest,
        side: None,
        damage,
    })
}

#[test]
fn only_sharp_blows_spill() {
    let mut pools = BloodPools::default();
    let level = (SiteId::Wilderness, 0);
    let at = Spot::new(0, 0);
    let harm = Points::whole(2);
    pools.spill_struck(level, at, (harm, struck(DamageType::Blunt)), 0);
    pools.spill_struck(level, at, (harm, None), 0);
    assert_eq!(pools.on(level).0.len(), 0);
    pools.spill_struck(level, at, (harm, struck(DamageType::Cut)), 0);
    let (spots, version) = pools.on(level);
    assert_eq!((spots.len(), version), (1, 1));
    // Another level has none.
    assert!(pools.on((SiteId::Wilderness, 1)).0.is_empty());
}

#[test]
fn levels_let_go_once_faded() {
    let mut pools = BloodPools::default();
    let level = (SiteId::Wilderness, 0);
    pools.spill(level, Spot::new(0, 0), Points::whole(1), 0);
    pools.age(TICKS_PER_POINT - 1);
    assert_eq!(pools.on(level).1, 1);
    pools.age(TICKS_PER_POINT);
    assert!(pools.levels.is_empty());
}
