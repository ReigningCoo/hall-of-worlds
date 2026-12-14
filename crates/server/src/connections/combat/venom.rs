//! A mob's venomous bite or sting on a player (Bestiary plan PR 10): the
//! venom its natural weapon carries (`combat::Natural::venom`) gets in as a
//! coating's poison does (`coating::enters`: a cut or stab that harmed) and
//! lies on them as a coating's wound (`coating::wound`): Health drained (never
//! to 0 on a player) and attributes lowered for a while.

use shared::coating::{enters, wound};
use shared::combat::{DamageType, Swing};
use shared::creature::CreatureKind;
use shared::vitals::Points;

use super::super::Client;

/// After a blow by a mob of `kind` with `swing` did `harm` of `damage` to
/// `client`, leaving them `left` per mille: whether venom got in.
pub(super) fn venom_in(
    client: &mut Client,
    (kind, swing): (CreatureKind, &Swing),
    (damage, harm, left): (Option<DamageType>, Points, u16),
    tick: u64,
) -> bool {
    let Some(venom) = swing.weapon.natural.and_then(|natural| natural.venom(kind)) else {
        return false;
    };
    if left == 0 || !enters(damage, harm) {
        return false;
    }
    let (sheet, situation) = client.sheet_and_situation();
    for effect in wound(&venom, tick) {
        sheet.add_effect(effect, situation, tick);
    }
    client.unsaved = true;
    client.send_sheet(tick);
    true
}
