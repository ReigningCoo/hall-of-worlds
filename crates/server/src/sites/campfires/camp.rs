//! A bandit camp's campfire (Bestiary plan PR 4): its bandits keep it
//! burning, so whenever a player is on the camp's level (inside it, or the
//! wilderness round it) and no fire is kept there, one is lit at the camp's
//! fire with its kindling full. A fire burnt out leaves its Ash as any does,
//! and is lit again. A cleared camp's (`quests::camp_cleared`) is never lit
//! again, so it burns out (PR 5).

use shared::campfire::{Campfire, MAX_KINDLING};
use shared::material::Material;
use shared::poi::PoiKind;
use shared::site::Site;

use super::keep_campfire;
use crate::ServerWorld;
use crate::storage::SiteId;

/// What the bandits burn.
const CAMP_WOOD: Material = Material::Oak;

/// Lights the camp's fire on `site`'s level `index` if it is a bandit camp's
/// and no fire is kept there.
pub(super) fn tend_camp_fire(world: &mut ServerWorld, site: SiteId, index: u32, now: u64) {
    if index != 0 {
        return;
    }
    let kept = world.site(site).levels.get(&index);
    if kept.is_some_and(|level| !level.campfires.is_empty()) {
        return;
    }
    let camp = match site {
        SiteId::Poi(chunk) if crate::quests::camp_cleared(world, chunk) => None,
        SiteId::Poi(chunk) => world.pois.in_chunk(chunk).map(|poi| (poi.kind, poi.seed)),
        SiteId::Dev { kind, seed, .. } => Some((kind, shared::rng::Seed::new(seed))),
        _ => None,
    };
    let Some((PoiKind::BanditCamp, seed)) = camp else {
        return;
    };
    let Some(at) = Site::new(PoiKind::BanditCamp, seed).camp_fire() else {
        return;
    };
    let mut fire = Campfire::lit(now, CAMP_WOOD);
    while fire.feed(now, CAMP_WOOD).is_ok() && fire.pieces_left(now) < MAX_KINDLING {}
    keep_campfire(world, (site, index, at), Some(fire));
}
