//! The boss `cargo xtask fight boss=<tier>` puts on one side.

use shared::item::Quality;
use shared::mob::BossRank;
use shared::sheet::Attributes;
use shared::vitals::{Points, Vitals};

/// A boss's tier by its name.
pub(super) fn tier_named(name: &str) -> Option<Quality> {
    (Quality::ALL.into_iter()).find(|tier| format!("{tier:?}").eq_ignore_ascii_case(name))
}

/// A boss's Health with these attributes, in thousandths of a point.
pub(super) fn boss_health(attributes: &Attributes, rank: BossRank) -> u64 {
    let points = Vitals::default().limits(attributes, 0).health;
    u64::from(Points::whole(rank.most_health(points)).milli())
}
