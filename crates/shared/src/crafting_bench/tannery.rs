//! Tanneries (leatherwork plan PR 3): which sites have one, and towns'
//! virtual one. A Tannery is wooden, 1 × 3, and holds no tools: its Vat is
//! its own, as a hearth's Oven (owner's), where a hide soaks with what goes
//! in with it until tanned (`shared::tanning`).

use crate::poi::PoiKind;

/// How likely a site of `kind` is to have a Tannery, in percent (Claude's
/// first guess): farms, which tan their own hides. Real ones stand in
/// leatherworkers' buildings, which are towns', so virtual
/// (`town_tannery`).
pub fn tannery_percent(kind: PoiKind) -> u64 {
    match kind {
        PoiKind::Farm => 30,
        _ => 0,
    }
}

/// Whether a site of `kind` gives a virtual Tannery, as `town_hearth` a
/// virtual hearth: towns, whose leatherworkers' buildings can't be entered.
pub fn town_tannery(kind: PoiKind) -> bool {
    super::town_hearth(kind)
}
