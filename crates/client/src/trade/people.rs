//! Who besides shops can be traded with (trading plan PR 6): other players
//! and NPCs within a trade's reach (`shared::trade::in_reach`), nearest first,
//! beggars before other NPCs (trading plan PR 7: giving them coins raises
//! standing). NPCs are the people kinds (those with an alignment) not
//! unfriendly to the player, as the server judges them; a player set never to
//! trade is listed greyed out. The player's own pets are listed too
//! (companions' home plan PR 9): their tack's pack can be traded with.
//! Other players' companions never are.

use shared::creature::CreatureKind;
use shared::id::Id;
use shared::sheet::Feeling;
use shared::spot::Spot;
use shared::trade::in_reach;

use super::state::Partner;

/// Someone on the map as the window sees them.
#[derive(Clone, Debug)]
pub(super) struct Seen {
    pub(super) id: Id,
    pub(super) kind: CreatureKind,
    pub(super) feeling: Feeling,
    pub(super) player: bool,
    pub(super) never_trades: bool,
    /// One of the player's own pets.
    pub(super) own_pet: bool,
    /// Someone else's companion, who takes things only from its owner.
    pub(super) anothers: bool,
    pub(super) name: String,
    pub(super) at: Spot,
}

/// Whether the server would trade with this NPC (besides its being in sight).
fn trades(seen: &Seen) -> bool {
    seen.own_pet || (!seen.anothers && npc_trades(seen.kind, seen.feeling))
}

/// Whether the server would trade with an NPC of this kind feeling this way:
/// a people kind (one with an alignment) not unfriendly.
pub(super) fn npc_trades(kind: CreatureKind, feeling: Feeling) -> bool {
    kind.alignment_leaning().is_some() && feeling != Feeling::Unfriendly
}

/// The players and the NPCs within reach of `at`, each nearest first (beggars
/// before other NPCs); NPCs alike numbered as shops are.
pub(super) fn people_near(at: Spot, seen: &[Seen]) -> (Vec<Partner>, Vec<Partner>) {
    let mut near: Vec<&Seen> = (seen.iter())
        .filter(|seen| in_reach(at, seen.at) && (seen.player || trades(seen)))
        .collect();
    near.sort_by_key(|seen| (at.distance(seen.at), seen.id));
    let players = (near.iter().filter(|seen| seen.player))
        .map(|seen| Partner {
            with: seen.id,
            name: seen.name.clone(),
            never: seen.never_trades,
        })
        .collect();
    let mut others: Vec<&&Seen> = near.iter().filter(|seen| !seen.player).collect();
    // A stable sort: still nearest first within each.
    others.sort_by_key(|seen| seen.kind != CreatureKind::Beggar);
    let mut npcs: Vec<Partner> = Vec::new();
    for seen in others {
        npcs.push(Partner {
            with: seen.id,
            name: numbered(&npcs, &seen.name),
            never: false,
        });
    }
    (players, npcs)
}

/// `name`, with a number after it when others before are alike ("Human 2").
pub(super) fn numbered(before: &[Partner], name: &str) -> String {
    let alike = (before.iter())
        .filter(|other| other.name == name || other.name.starts_with(&format!("{name} ")))
        .count();
    match alike {
        0 => name.to_owned(),
        n => format!("{name} {}", n + 1),
    }
}
