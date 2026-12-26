//! A hireling's behaviour script and toggles in the mob brains (companions
//! plan PR 12): its kit worked out from how it is rolled (gear, the spells
//! its magic knows, attributes), and what its script's row
//! (`shared::companion::ScriptDef`) and toggles change: courage and fear
//! (`courage`, `shaken_hurt`), keeping range (archers, casters), the spells
//! it likes (`cast`), drinking, picking up coins (`desire`'s fetching),
//! holding its place (`fight`), staying by its owner and flanking
//! (`script_options`, in the scorer).

use shared::behaviour::Member;
use shared::companion::{CompanionKind, Kit, ScriptDef};
use shared::grimoire::{Grimoire, MagicStyle};
use shared::id::Id;

use super::super::choice::{Choice, Other, Scored};
use super::super::{Mob, Spot, cells_apart};
use super::CompanionBody;
use super::made::owners_band;

/// The kit of hireling `id` of `owner`, rolled as `body`: what its gear,
/// spells and attributes are (its job's weapon and magic among them), the
/// same each time it is made.
pub(crate) fn companion_kit(
    grimoire: &Grimoire,
    (id, owner): (Id, Id),
    body: CompanionBody,
) -> Kit {
    let mut spawn = super::spawn_as(body.seed, body.kind, body.gender, (0, 0));
    if let Some(job) = body.job {
        job.with_gear(&mut spawn.gear);
    }
    let attributes = shared::companion::board::with_quality(spawn.attributes, body.quality);
    let member = Member {
        kind: body.kind,
        band: owners_band(owner),
    };
    let magic = super::magic_of(member, body.job, id, grimoire);
    let roles = (magic.iter())
        .flat_map(|magic| magic.spells.iter())
        .flat_map(|known| known.roles.iter().copied());
    let gear = spawn.gear.iter().map(|(kind, _)| *kind);
    Kit::of(&attributes, gear, roles)
}

/// What a turn waiting in place costs a hireling holding its place in a
/// fight (`fight.rs`): a step's worth.
pub(in crate::entities) const HOLD_COST: u32 =
    shared::movement::STRAIGHT_COST * shared::energy::SITE_STEP_SCALE;

impl Mob {
    /// A hireling's script's row; `None` for anyone else (pets, escortees
    /// and mobs fight by their race alone).
    pub(in crate::entities) fn script_def(&self) -> Option<ScriptDef> {
        let tie = self.companion.as_ref()?;
        (tie.kind == CompanionKind::Hireling).then(|| tie.script.def())
    }

    /// A hireling's toggles; `None` for anyone else.
    fn toggles(&self) -> Option<shared::companion::Toggles> {
        let tie = self.companion.as_ref()?;
        (tie.kind == CompanionKind::Hireling).then_some(tie.toggles)
    }

    /// Whether it steps back to keep its enemy at a range while shooting or
    /// casting: any mob does, a hireling only by its script and not holding.
    pub(in crate::entities) fn keeps_range(&self) -> bool {
        let holds = self.holds();
        self.script_def()
            .is_none_or(|def| def.keeps_range && !holds)
    }

    /// Whether it holds its place in a fight (a hireling's Hold toggle).
    pub(in crate::entities) fn holds(&self) -> bool {
        self.toggles().is_some_and(|toggles| toggles.hold)
    }

    /// Whether it casts its spells (a hireling's Spells toggle).
    pub(in crate::entities) fn casts_spells(&self) -> bool {
        self.toggles().is_none_or(|toggles| toggles.spells)
    }

    /// Whether it drinks potions (a hireling's Potions toggle).
    pub(in crate::entities) fn drinks_potions(&self) -> bool {
        self.toggles().is_none_or(|toggles| toggles.potions)
    }

    /// Whether, as a hireling, it picks up coins for its owner now: its
    /// Coins toggle on, standing, and not fighting.
    pub(in crate::entities) fn picks_up_coins(&self) -> bool {
        let up = !self.knocked_out() && self.foes.fights.is_empty();
        up && self.toggles().is_some_and(|toggles| toggles.coins)
    }

    /// The style its spells are chosen by: a hireling's script's, else its
    /// own.
    pub(in crate::entities) fn magic_style(&self, own: MagicStyle) -> MagicStyle {
        self.script_def().map_or(own, |def| def.style)
    }

    /// A companion's options moved (`choose`): no going after an enemy
    /// further than its leash (`leash.rs`) from its owner (unless beside it),
    /// and a hireling's script's flanking bonus for one already fighting
    /// someone else on its side.
    pub(in crate::entities) fn script_options(
        &self,
        spots: &[Spot],
        others: &[Other],
        options: &mut Vec<Scored>,
    ) {
        let Some(tie) = self.companion.as_ref() else {
            return;
        };
        let owner_at = (spots.iter())
            .find(|spot| spot.id == tie.owner)
            .map(|spot| spot.position);
        let leash = self.leash();
        let at = |who: Id| spots.iter().find(|spot| spot.id == who).map(|s| s.position);
        options.retain(|option| {
            let Choice::Attack(who) = option.choice else {
                return true;
            };
            match (leash, owner_at, at(who)) {
                (Some(leash), Some(owner), Some(them)) => {
                    cells_apart(owner, them) <= leash || cells_apart(self.position, them) <= 1
                }
                _ => true,
            }
        });
        let flank = self.script_def().map_or(0, |def| def.flank);
        if flank == 0 {
            return;
        }
        for option in options.iter_mut() {
            let Choice::Attack(who) = option.choice else {
                continue;
            };
            let busy = (others.iter())
                .find(|other| other.id == who)
                .and_then(|o| o.target);
            if busy.is_some_and(|them| them != self.id && tie.sides_with(them)) {
                option.score += flank;
            }
        }
    }
}
