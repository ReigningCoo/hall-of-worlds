//! A hireling's script and toggles in the mob brains: courage and fear,
//! keeping range, the spells it likes, holding, drinking, coins, staying by
//! its owner and flanking; pets and wild mobs untouched.

use std::sync::LazyLock;

use shared::behaviour::Member;
use shared::companion::{CompanionKind, Script, Stance, Toggles};
use shared::creature::CreatureKind;
use shared::grimoire::MagicStyle;
use shared::id::Id;

use super::super::choice::{Choice, Other, Scored};
use super::super::tests::{beside_a_mob, the_mob};
use super::super::{Mob, Spot};
use super::Tie;

/// A player and the mob beside them, as every test here starts: made once, as
/// making them enters a castle. Each test changes only its own copy of the mob.
static PAIR: LazyLock<(Id, Mob)> = LazyLock::new(|| {
    let test = beside_a_mob(CreatureKind::Human, 3);
    (test.client.entity_id(), the_mob(&test))
});

/// A mob of `kind` made a companion of `kind` by a player, fighting by
/// `script` with `toggles`.
fn companion(kind: CompanionKind, script: Script, toggles: Toggles) -> Mob {
    let (owner, mut mob) = PAIR.clone();
    let mut tie = Tie::new(owner, kind, "Tom".into(), Stance::Assist);
    tie.script = script;
    tie.toggles = toggles;
    mob.companion = Some(tie);
    mob
}

fn hireling(script: Script) -> Mob {
    companion(CompanionKind::Hireling, script, Toggles::default())
}

fn spot(id: Id, position: (i64, i64)) -> Spot {
    Spot {
        id,
        character: None,
        kind: CreatureKind::Human,
        position,
        at: shared::spot::Spot::middle_of(position),
        scent: 100,
        member: None,
        flight: None,
        sneaking: false,
    }
}

fn attack(who: Id) -> Scored {
    Scored {
        choice: Choice::Attack(who),
        score: 50,
    }
}

#[test]
fn scripts_move_courage_before_morale_and_only_for_hirelings() {
    assert_eq!(hireling(Script::Berserker).courage(10), 100);
    assert_eq!(hireling(Script::Healer).courage(50), 30);
    assert_eq!(hireling(Script::Guardian).courage(50), 65);
    let pet = companion(CompanionKind::Pet, Script::Berserker, Toggles::default());
    assert_eq!(pet.courage(10), 10);
    let mut low = hireling(Script::Berserker);
    low.companion.as_mut().unwrap().morale = Some(0);
    assert!(low.courage(10) < 100);
}

#[test]
fn a_berserker_is_never_shaken() {
    for (script, hurt) in [(Script::Guardian, 40), (Script::Berserker, 20)] {
        let mut mob = hireling(script);
        mob.companion.as_mut().unwrap().shaken = Some(1);
        assert_eq!(mob.shaken_hurt(20), hurt, "{script:?}");
    }
}

#[test]
fn archers_casters_healers_and_warders_keep_range_unless_holding() {
    for script in Script::ALL {
        let keeps = matches!(
            script,
            Script::Archer | Script::Caster | Script::Healer | Script::Warder
        );
        assert_eq!(hireling(script).keeps_range(), keeps, "{script:?}");
        let held = Toggles {
            hold: true,
            ..Toggles::default()
        };
        let holding = companion(CompanionKind::Hireling, script, held);
        assert!(holding.holds() && !holding.keeps_range());
    }
    let pet = companion(CompanionKind::Pet, Script::Guardian, Toggles::default());
    assert!(pet.keeps_range() && !pet.holds());
}

#[test]
fn each_script_likes_its_own_spells() {
    let style = |script| hireling(script).magic_style(MagicStyle::Generalist);
    assert_eq!(style(Script::Healer), MagicStyle::Healer);
    assert_eq!(style(Script::Guardian), MagicStyle::Warder);
    assert_eq!(style(Script::Caster), MagicStyle::Striker);
    assert_eq!(style(Script::Skirmisher), MagicStyle::Hexer);
    let pet = companion(CompanionKind::Pet, Script::Healer, Toggles::default());
    assert_eq!(pet.magic_style(MagicStyle::Hexer), MagicStyle::Hexer);
}

#[test]
fn toggles_turn_off_spells_potions_and_coins() {
    let on = hireling(Script::Caster);
    assert!(on.casts_spells() && on.drinks_potions() && on.picks_up_coins());
    let none = Toggles {
        potions: false,
        spells: false,
        coins: false,
        hold: false,
    };
    let off = companion(CompanionKind::Hireling, Script::Caster, none);
    assert!(!off.casts_spells() && !off.drinks_potions() && !off.picks_up_coins());
    let mut fighting = hireling(Script::Caster);
    fighting.foes.fights.push(Id::for_test(77));
    assert!(!fighting.picks_up_coins());
    let pet = companion(CompanionKind::Pet, Script::Caster, none);
    assert!(pet.casts_spells() && pet.drinks_potions() && !pet.picks_up_coins());
}

#[test]
fn a_guardian_goes_after_no_enemy_far_from_its_owner() {
    let mut mob = hireling(Script::Guardian);
    let owner = mob.companion.as_ref().unwrap().owner;
    let (near, far, beside) = (Id::for_test(70), Id::for_test(71), Id::for_test(72));
    let spots = [
        spot(owner, (0, 0)),
        spot(near, (3, 0)),
        spot(far, (10, 0)),
        spot(beside, (1, 9)),
    ];
    let mut options = vec![attack(near), attack(far), attack(beside), attack(far)];
    options.push(Scored {
        choice: Choice::Flee(far),
        score: 5,
    });
    mob.position = (1, 8);
    mob.script_options(&spots, &[], &mut options);
    let left: Vec<_> = options.iter().map(|o| o.choice).collect();
    let want = [
        Choice::Attack(near),
        Choice::Attack(beside),
        Choice::Flee(far),
    ];
    assert_eq!(left, want);
    // A Berserker has no leash, but when following.
    let mut berserker = hireling(Script::Berserker);
    let mut options = vec![attack(far)];
    berserker.position = (1, 0);
    berserker.script_options(&spots, &[], &mut options);
    assert_eq!(options.len(), 1);
    let further = [spot(owner, (0, 0)), spot(far, (11, 0))];
    if let Some(tie) = berserker.companion.as_mut() {
        tie.stance = Stance::Follow;
    }
    berserker.script_options(&further, &[], &mut options);
    assert!(options.is_empty());
}

#[test]
fn a_skirmisher_flanks_an_enemy_fighting_its_owner() {
    let mob = hireling(Script::Skirmisher);
    let owner = mob.companion.as_ref().unwrap().owner;
    let (busy, idle) = (Id::for_test(70), Id::for_test(71));
    let other = |id, target| Other {
        guard: false,
        id,
        member: Member {
            kind: CreatureKind::Goblin,
            band: Default::default(),
        },
        position: (5, 5),
        fights: true,
        target,
    };
    let others = [other(busy, Some(owner)), other(idle, Some(mob.id))];
    let mut options = vec![attack(busy), attack(idle)];
    mob.script_options(&[], &others, &mut options);
    assert_eq!(options[0].score, 80);
    assert_eq!(options[1].score, 50);
}

#[test]
fn a_hirelings_job_decides_its_magic_and_kit() {
    use shared::companion::Job;
    let grimoire = shared::grimoire::Grimoire::built_in_ref();
    let owner = Id::for_test(77);
    for n in 0..30 {
        let id = Id::for_test(1000 + n);
        let body = |job| super::CompanionBody {
            kind: CreatureKind::Human,
            gender: shared::gender::Gender::Neutral,
            seed: shared::rng::Seed::new(n as u64),
            quality: shared::item::Quality::Common,
            job,
        };
        for job in Job::ALL {
            let kit = super::companion_kit(grimoire, (id, owner), body(Some(job)));
            assert_eq!(kit.lacks(job.script()), None, "{job:?} {n}");
            assert_eq!(kit.script_now(Some(job.script())), job.script());
        }
        let mut mob = hireling(Script::Guardian);
        mob.id = id;
        if let Some(tie) = mob.companion.as_mut() {
            tie.job = Some(Job::Warder);
        }
        let magic = mob.magic(grimoire).expect("a Warder casts");
        assert_eq!(magic.style, MagicStyle::Warder);
    }
}
