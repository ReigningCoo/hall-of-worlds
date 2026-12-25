//! `Populations`: every level in use's mobs, kept by `ServerWorld`.

use std::collections::BTreeMap;

mod area_mob;
pub(crate) mod arena_view;

use shared::dungeon::Cell;
use shared::fog::FogDensity;

use super::Population;
use crate::storage::SiteId;

/// The mobs on the levels in use.
/// The second is how each race behaves on this server (`BehaviourTable`, its
/// mods'), which mobs' choices go by; the last the spells mobs may know
/// (`GrimoireTable`, its mods'). The seventh, when set, are the brains mobs
/// think with in place of the built-in ones: the arena's (`crate::arena`).
#[derive(Debug, Default)]
pub(crate) struct Populations(
    pub(crate) BTreeMap<(SiteId, u32), Population>,
    pub(crate) std::sync::Arc<shared::behaviour::Behaviours>,
    pub(crate) crate::connections::MobShots, // their shots in flight
    pub(crate) crate::sites::inn::InnFolks,  // the inn's folk, minded by it
    pub(crate) crate::connections::cast::MobCasts, // their spells under way
    pub(crate) std::sync::Arc<shared::grimoire::Grimoire>,
    pub(crate) Option<std::sync::Arc<super::brain::Brains>>, // the arena's brains
);

impl Populations {
    /// None yet, going by these behaviours and this grimoire.
    pub(crate) fn new(shared: &crate::server_world::Shared) -> Self {
        Self(
            BTreeMap::new(),
            shared.behaviours.clone(),
            Default::default(),
            Default::default(),
            Default::default(),
            shared.grimoire.clone(),
            None,
        )
    }

    /// Forgets a site's: it is being made anew.
    pub(crate) fn forget_site(&mut self, id: SiteId) {
        self.0.retain(|(site, _), _| *site != id);
        (self.3).0.retain(|(site, _), _| *site != id);
        (self.3).1.retain(|_, welcome| welcome.site() != id);
    }

    /// Sets a level's weather for its mobs (`sites::tell_weather`): the fog on
    /// its outside cells and whether snow lies there.
    pub(crate) fn set_weather(&mut self, place: (SiteId, u32), fog: FogDensity, snow: bool) {
        if let Some(population) = self.0.get_mut(&place) {
            population.level.set_outdoor_fog(fog);
            population.level.set_snow_lies(snow);
        }
    }

    /// Sets the spell fog (steam, the Fog spell) on a cell of a level for its
    /// mobs (`sites::sync_spell_marks`), so it hides from them as from players.
    pub(crate) fn set_spell_fog(
        &mut self,
        place: (SiteId, u32),
        (x, y): (i64, i64),
        fog: FogDensity,
    ) {
        if let Some(population) = self.0.get_mut(&place)
            && population.level.spell_fog_at(x, y) != fog
        {
            population.level.set_spell_fog(x, y, fog);
        }
    }

    /// Water a spell froze at a cell of a level, `was` before, is `wanted` for
    /// its mobs now (`Population::set_frozen`).
    pub(crate) fn set_frozen(
        &mut self,
        place: (SiteId, u32),
        cell: (i64, i64),
        (was, wanted): (Cell, Cell),
        tick: u64,
    ) {
        if let Some(population) = self.0.get_mut(&place) {
            population.set_frozen(cell, (was, wanted), tick);
        }
    }

    pub(crate) fn forget_all(&mut self) {
        self.0.clear();
        (self.3).0.clear();
        (self.3).1.clear();
    }
}
