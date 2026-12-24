//! Every kind's life stages, whether or not anyone butchers it: a kept or
//! hunted animal's from its carcass, a mute swan's its own here, as swans are
//! neither kept nor eaten.

use std::sync::LazyLock;

use super::{Adult, Carcass, Sexed, Stages};
use crate::creature::CreatureKind;

/// Cygnets grow for four months and turn white in their second year.
static SWAN: LazyLock<Stages> = LazyLock::new(|| Stages {
    young: "cygnet".into(),
    juvenile: Sexed {
        female: "young pen".into(),
        male: "young cob".into(),
    },
    adult: Adult {
        female: "pen".into(),
        male: "cob".into(),
        castrate: None,
        others: Vec::new(),
    },
    young_until: 96,
    juvenile_until: 432,
});

/// This kind's life stages; none for one always grown.
pub fn stages_of(kind: CreatureKind) -> Option<&'static Stages> {
    match kind {
        CreatureKind::MuteSwan => Some(&SWAN),
        kind => Carcass::of_kind(kind).and_then(|animal| animal.stages),
    }
}
