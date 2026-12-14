//! A constrictor's coils on a player (Bestiary plan PR 13): a python's Coils
//! blow that lands and leaves them alive wraps them, held still
//! (`shared::creature::coiled`) as a trap's hold is (`trapped`), unless they
//! are still held from the last.

use shared::bonus::Source;
use shared::combat::Swing;
use shared::creature::{CreatureKind, coiled};
use shared::ranged::Tangle;

use crate::connections::Client;
use crate::connections::trapped::lay_trap_effect;

/// After a blow by a mob of `kind` and `strength` with `swing` landed on
/// `client` (on a place of their body: `struck`), leaving them `left` per
/// mille: whether its coils took hold.
pub(super) fn coils_in(
    client: &mut Client,
    (kind, strength, swing): (CreatureKind, u16, &Swing),
    (struck, left): (bool, u16),
    tick: u64,
) -> bool {
    let Some(natural) = swing.weapon.natural else {
        return false;
    };
    if !struck || left == 0 || !kind.constricts(natural) {
        return false;
    }
    let held = Source::Entangled(Tangle::Constricted);
    let effects = &client.sheet.effects.0;
    if effects.iter().any(|e| e.source == held && e.lasts(tick)) {
        return false;
    }
    let own = client.sheet.attributes_with(&client.inventory.worn, tick);
    let size = kind.def().size;
    let Some(effect) = coiled(
        kind,
        natural,
        size,
        strength,
        client.size(),
        own.strength,
        tick,
    ) else {
        return false;
    };
    lay_trap_effect(client, effect, tick);
    client.send_sheet(tick);
    true
}
