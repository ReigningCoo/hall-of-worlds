//! Which keys fights, spells and traps sound by (sound effects plan PR 5).

use std::collections::HashMap;

use shared::ability::Ability;
use shared::blade::Family as Blade;
use shared::body::Side;
use shared::combat::{DamageType, HarmKind, Struck, WeaponType};
use shared::hit_location::PartKind;
use shared::id::Id;
use shared::protocol::{CastNews, Landed, MissileId, MissileNews, ServerMessage, SpellNews};
use shared::ranged::Family;
use shared::spell::{Effect, Look, Part};
use shared::spot::Spot;
use shared::trap::{Burst, Device, Disarmed, KnownTrap, TrapAt, TrapBurst, TrapPiece};
use shared::vitals::Points;

use super::combat_keys::{Met, hit_keys, landed_keys, loose_key, start_key};
use super::spells::{SpellSound, spell_sounds};
use super::traps::{TrapSound, sprung, trap_sounds};
use crate::common::wield::{Held, Wield};

fn sword() -> Vec<Wield> {
    vec![Wield {
        side: Side::Right,
        held: Held::Weapon {
            weapon: WeaponType::Blade(Blade::Sword),
            two_handed: false,
        },
    }]
}

fn bow() -> Vec<Wield> {
    vec![Wield {
        side: Side::Left,
        held: Held::Ranged(Family::Bow),
    }]
}

fn cut() -> Option<Struck> {
    Some(Struck {
        part: PartKind::Head,
        side: None,
        damage: DamageType::Cut,
    })
}

#[test]
fn a_swing_sounds_by_the_weapon_held_else_unarmed() {
    let key = start_key(Ability::Attack, &sword());
    assert_eq!(key.as_deref(), Some("combat.swing.blade.sword"));
    let key = start_key(Ability::Attack, &[]);
    assert_eq!(key.as_deref(), Some("combat.swing.unarmed"));
    let key = start_key(Ability::Kick, &sword());
    assert_eq!(key.as_deref(), Some("combat.swing.kick"));
}

#[test]
fn a_bow_is_drawn_then_loosed_and_spells_start_silently() {
    let key = start_key(Ability::RangedAttack, &bow());
    assert_eq!(key.as_deref(), Some("combat.draw.bow"));
    assert_eq!(loose_key(&bow()), "combat.loose.bow");
    assert_eq!(loose_key(&[]), "combat.loose");
    assert_eq!(start_key(Ability::Magic, &sword()), None);
}

#[test]
fn armour_met_sounds_by_its_hardness() {
    assert_eq!(Met::of(None), Met::Flesh);
    assert_eq!(Met::of(Some(30)), Met::Soft);
    assert_eq!(Met::of(Some(100)), Met::Hard);
}

#[test]
fn a_hit_sounds_by_its_damage_and_what_it_met_with_a_critical_over_it() {
    let keys = hit_keys(false, cut(), true, HarmKind::Blow, Met::Hard);
    assert_eq!(keys, ["combat.hit.cut.hard", "combat.critical"]);
    let keys = hit_keys(true, cut(), false, HarmKind::Blow, Met::Soft);
    assert_eq!(keys, ["combat.hit.cut.soft.glance"]);
    let keys = hit_keys(false, None, false, HarmKind::Blow, Met::Flesh);
    assert_eq!(keys, ["combat.hit"]);
    let keys = hit_keys(false, cut(), false, HarmKind::Blow, Met::Unknown);
    assert_eq!(keys, ["combat.hit.cut"]);
}

#[test]
fn poison_and_bleeding_have_their_own_and_spells_none() {
    let poison = hit_keys(false, None, false, HarmKind::Poison, Met::Flesh);
    assert_eq!(poison, ["combat.harm.poison"]);
    let bleed = hit_keys(false, None, false, HarmKind::Bleed, Met::Flesh);
    assert_eq!(bleed, ["combat.harm.bleed"]);
    assert!(hit_keys(false, None, false, HarmKind::Magic, Met::Flesh).is_empty());
}

#[test]
fn landing_blocked_or_reaching_nobody_sounds_and_crafts_do_not() {
    assert_eq!(landed_keys(&Landed::Blocked, Met::Flesh), ["combat.block"]);
    assert_eq!(landed_keys(&Landed::Fizzled, Met::Flesh), ["combat.miss"]);
    assert!(landed_keys(&Landed::Split(3), Met::Flesh).is_empty());
    let hit = Landed::Hit {
        harm: Points::ZERO,
        left: 900,
        struck: cut(),
        critical: false,
        kind: HarmKind::Blow,
    };
    assert_eq!(landed_keys(&hit, Met::Hard), ["combat.hit.cut.hard.glance"]);
}

fn fire() -> Look {
    let mut look = Look::default();
    look.parts[0] = Some(Part::plain(Effect::Fire));
    look.parts[1] = Some(Part::reversed(Effect::Heal));
    look
}

#[test]
fn each_effect_landing_sounds_once_in_the_middle_of_its_spots() {
    let news = ServerMessage::Spell(SpellNews::Landed {
        on: vec![Spot::new(0, 0), Spot::new(480, 0)],
        look: fire(),
    });
    let at = Spot::new(240, 0);
    let expected = [
        SpellSound::At(at, "spell.fire".to_owned()),
        SpellSound::At(at, "spell.harm".to_owned()),
    ];
    assert_eq!(spell_sounds(&news), expected);
}

#[test]
fn casts_and_missiles_sound_by_caster_and_what_they_carry() {
    let begun = ServerMessage::Cast(None, CastNews::Begun(Vec::new()));
    let expected = [SpellSound::ByCaster(None, "spell.cast".to_owned())];
    assert_eq!(spell_sounds(&begun), expected);
    let id = MissileId {
        caster: Id::for_test(9),
        number: 1,
    };
    let landed = ServerMessage::Missile(MissileNews::Landed {
        id,
        at: Spot::new(5, 6),
    });
    let expected = [SpellSound::At(
        Spot::new(5, 6),
        "spell.missile.land".to_owned(),
    )];
    assert_eq!(spell_sounds(&landed), expected);
}

fn known(id: Id, device: Device, seen: bool) -> KnownTrap {
    KnownTrap {
        id,
        at: TrapAt::Cell { x: 2, y: 3 },
        piece: Some(TrapPiece::Device(device)),
        seen,
        safety: None,
        own: false,
    }
}

#[test]
fn a_known_trap_turning_seen_has_sprung() {
    let (pit, alarm) = (Id::for_test(1), Id::for_test(2));
    let before = HashMap::from([(pit, false), (alarm, false)]);
    let now = [
        known(pit, Device::Pit { spikes: false }, true),
        known(alarm, Device::Alarm, false),
    ];
    let at = Spot::middle_of((2, 3));
    assert_eq!(
        sprung(&before, &now),
        [TrapSound::At(at, "trap.spring.pit".to_owned())]
    );
    let after = HashMap::from([(pit, true)]);
    assert!(sprung(&after, &now).is_empty());
}

#[test]
fn caltrops_seen_from_the_first_never_spring() {
    let caltrops = Id::for_test(3);
    let now = [known(caltrops, Device::Caltrops, true)];
    assert!(sprung(&HashMap::new(), &now).is_empty());
}

#[test]
fn bursts_and_disarming_sound() {
    let burst = |seconds| {
        ServerMessage::Spell(SpellNews::TrapBurst(TrapBurst {
            cells: vec![(1, 1), (2, 2), (3, 3)],
            burst: Burst::Spores,
            seconds,
        }))
    };
    let at = Spot::middle_of((2, 2));
    assert_eq!(
        trap_sounds(&burst(8)),
        [TrapSound::At(at, "trap.burst.spores".to_owned())]
    );
    assert!(trap_sounds(&burst(7)).is_empty(), "come upon later");
    let set_off = ServerMessage::AbilityLanded {
        who: None,
        target: None,
        landed: Landed::Disarmed(Disarmed::SetOff),
    };
    assert_eq!(
        trap_sounds(&set_off),
        [TrapSound::Here("trap.spring".to_owned())]
    );
}
