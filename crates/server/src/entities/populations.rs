//! `Populations`: every level in use's mobs, kept by `ServerWorld`.

use std::collections::BTreeMap;

use super::Population;
use crate::storage::SiteId;

/// The mobs on the levels in use.
/// The second is how each race behaves on this server (`BehaviourTable`, its
/// mods'), which mobs' choices go by.
#[derive(Debug, Default)]
pub(crate) struct Populations(
    pub(crate) BTreeMap<(SiteId, u32), Population>,
    pub(crate) std::sync::Arc<shared::behaviour::Behaviours>,
    pub(crate) crate::connections::MobShots, // their shots in flight
    pub(crate) crate::sites::inn::InnFolks,  // the inn's folk, minded by it
);

impl Populations {
    /// Forgets a site's: it is being made anew.
    pub(crate) fn forget_site(&mut self, id: SiteId) {
        self.0.retain(|(site, _), _| *site != id);
        (self.3).0.retain(|(site, _), _| *site != id);
        (self.3).1.retain(|_, welcome| welcome.site() != id);
    }

    pub(crate) fn forget_all(&mut self) {
        self.0.clear();
        (self.3).0.clear();
        (self.3).1.clear();
    }
}
