//! The mobs on a level as a Saved Area keeps them (`shared::saved_area`):
//! each as it would spawn, where it stands, and what it carries and wears.

use shared::mob::Spawn;
use shared::saved_area::AreaMob;

use super::super::Mob;
use crate::ServerWorld;
use crate::storage::SiteId;

impl ServerWorld {
    /// The mobs on level `place` now, at their spots: a level's own, the
    /// boss and those developer tools made, not companions, escortees, the
    /// inn's folk or other passers-through. One a level's save keeps a
    /// record of keeps its gear and what it carries.
    pub(crate) fn area_mobs(&self, place: (SiteId, u32)) -> Vec<AreaMob> {
        let Some(population) = self.populations.0.get(&place) else {
            return Vec::new();
        };
        (population.mobs.iter())
            .filter(|mob| kept_in_area(mob))
            .map(|mob| {
                let home = self.sites.get(&mob.kept_with(place.0));
                let level = home.and_then(|site| site.levels.get(&mob.home_level));
                let record = level.and_then(|level| level.records.get(&mob.id));
                AreaMob {
                    spawn: spawn_of(mob),
                    spot: Some(mob.spot),
                    carried: record.map(|r| r.carried.clone()).unwrap_or_default(),
                    gear: (record.and_then(|r| r.gear.as_ref()))
                        .or_else(|| self.wilderness.areas.gear_of(mob.id))
                        .cloned(),
                }
            })
            .collect()
    }
}

/// Whether a Saved Area keeps it: a level's own or the boss (`is_kept`), or
/// one made by developer tools, and nobody's companion or escortee.
fn kept_in_area(mob: &Mob) -> bool {
    (mob.is_kept() || mob.is_dev_made())
        && mob.companion.is_none()
        && mob.escort.is_none()
        && mob.inn.is_none()
}

/// The mob as it would spawn where it stands now: its kind, looks and
/// build as rolled; its gear is kept apart (`AreaMob::gear`). Numbered
/// again when loaded.
fn spawn_of(mob: &Mob) -> Spawn {
    Spawn {
        number: 0,
        kind: mob.kind,
        position: mob.position,
        appearance: mob.appearance.clone(),
        gender: mob.gender,
        alignment: mob.alignment,
        attributes: mob.rolled,
        gear: Vec::new(),
        coins: 0,
        penned: mob.penned,
        band: mob.band,
        hive: None,
        size: mob.own_size,
        void: mob.void,
        boss: mob.boss,
    }
}
