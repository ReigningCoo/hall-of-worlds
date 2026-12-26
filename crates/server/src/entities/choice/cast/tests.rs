use shared::combat::Body;
use shared::creature::CreatureKind;
use shared::dungeon::{Cell, Level};
use shared::grimoire::{Grimoire, MagicStyle, MobMagic, Role};
use shared::id::Id;
use shared::skill::Skills;
use shared::spell::spell_cost;
use shared::spot::Spot;
use shared::vitals::Points;

use super::super::Choice;
use super::memory::CastMemory;
use super::need::{
    ALWAYS_SAVES, CAST_AT_LEAST, HEAL_SELF_AT, NEVER_SAVES, affords, heal_friend, heal_self,
    reserve, saves_heal, score,
};
use super::options::{CastOption, GUARD_AGAIN, View, cast_options};

fn me() -> Id {
    Id::stand_in(1)
}

fn enemy() -> Id {
    Id::stand_in(2)
}

fn friend() -> Id {
    Id::stand_in(3)
}

#[test]
fn it_heals_itself_only_once_half_its_health_is_lost() {
    assert_eq!(heal_self(HEAL_SELF_AT - 1), 0);
    assert!(heal_self(HEAL_SELF_AT) > 0);
    assert!(heal_self(90) > heal_self(60));
}

#[test]
fn its_band_about_makes_healing_a_friend_worth_more() {
    assert_eq!(heal_friend(10, 3), 0);
    assert!(heal_friend(60, 3) > heal_friend(60, 0));
    assert_eq!(heal_friend(60, 3), heal_friend(60, 9), "for at most 3");
}

#[test]
fn styles_weigh_their_roles() {
    assert_eq!(score(MagicStyle::Striker, Role::Dispel, 100), 0, "never");
    assert_eq!(score(MagicStyle::Healer, Role::Harm, 0), 0, "not needed");
    let heal = |style| score(style, Role::HealFriend, 60);
    assert!(heal(MagicStyle::Healer) > heal(MagicStyle::Striker));
    let harm = |style| score(style, Role::Harm, 60);
    assert!(harm(MagicStyle::Striker) > harm(MagicStyle::Warder));
}

#[test]
fn mana_is_kept_back_for_an_emergency_heal() {
    let heal = [Role::HealSelf];
    let harm = [Role::Harm];
    let known = [
        (&heal[..], Points::whole(6)),
        (&harm[..], Points::whole(4)),
        (&heal[..], Points::whole(9)),
    ];
    let full = Points::whole(20);
    let kept = reserve(known, full).expect("it has a heal");
    assert_eq!(kept, Points::whole(6), "the cheapest heal");
    assert_eq!(reserve([(&harm[..], Points::whole(4))], full), None);
    assert!(!affords(Points::whole(8), Points::whole(4), kept, false));
    assert!(affords(Points::whole(10), Points::whole(4), kept, false));
    assert!(
        affords(Points::whole(6), Points::whole(6), kept, true),
        "the heal itself"
    );
}

#[test]
fn no_mana_is_kept_back_for_a_heal_dearer_than_all_it_can_have() {
    let heal = [Role::HealSelf];
    let known = |cost| [(&heal[..], Points::whole(cost))];
    let full = Points::whole(20);
    assert_eq!(reserve(known(21), full), None);
    assert_eq!(reserve(known(20), full), Some(full), "just affordable");
}

#[test]
fn the_cleverer_the_likelier_it_saves_its_heal() {
    let saving = |intellect| {
        (0..1000)
            .filter(|&n| saves_heal(Id::for_test(n), intellect))
            .count()
    };
    assert_eq!(saving(0), 0);
    assert_eq!(saving(NEVER_SAVES), 0);
    assert_eq!(saving(ALWAYS_SAVES), 1000);
    assert_eq!(saving(u16::MAX), 1000);
    let middle = saving((NEVER_SAVES + ALWAYS_SAVES) / 2);
    assert!((400..600).contains(&middle), "{middle}");
    assert!(saving(80) < middle && middle < saving(120));
}

/// A caster of `style` knowing these grimoire spells, every skill at 30%.
fn magic(style: MagicStyle, keys: &[&str]) -> MobMagic {
    let grimoire = Grimoire::built_in();
    let mut skills = Skills::default();
    skills.set_all(30);
    MobMagic {
        style,
        magic_percent: 30,
        spells: (keys.iter())
            .map(|key| grimoire.get(key).expect("in the grimoire").clone())
            .collect(),
        skills,
    }
}

/// An open room 30 cells wide, all floor.
fn room() -> Level {
    let mut level = Level::new(0, 0, 30, 5);
    for x in 0..30 {
        for y in 0..5 {
            level.set(x, y, Cell::Floor);
        }
    }
    level
}

fn body(x: i64) -> Body {
    let size = CreatureKind::Goblin.def().size;
    Body::on(None, Spot::middle_of((x, 2)), size)
}

/// A goblin at the room's west end, its enemy `apart` cells east, plenty of
/// Mana.
fn view(level: &Level, hurt: i32, apart: i64) -> View<'_> {
    View {
        level,
        id: me(),
        me: body(0),
        hurt,
        cursed: false,
        fleeing: false,
        enemy: Some((enemy(), body(apart))),
        friends: Vec::new(),
        memory: CastMemory::default(),
        mana: Points::whole(1000),
        full: Points::whole(1000),
        saves: true,
        tick: 1000,
    }
}

fn best(options: &[CastOption]) -> Option<(Role, Id)> {
    options.first().map(|option| (option.role, option.at))
}

#[test]
fn hurt_badly_it_heals_itself_before_harming() {
    let level = room();
    let magic = magic(MagicStyle::Generalist, &["fire_bolt", "mend"]);
    let options = cast_options(&magic, &view(&level, 80, 4));
    assert_eq!(best(&options), Some((Role::HealSelf, me())));
    let options = cast_options(&magic, &view(&level, 0, 4));
    assert_eq!(best(&options), Some((Role::Harm, enemy())));
    assert!(
        options
            .iter()
            .all(|option| option.scored.score >= CAST_AT_LEAST)
    );
    assert!(matches!(options[0].scored.choice, Choice::Cast { spell: 0, at } if at == enemy()));
}

#[test]
fn it_harms_only_an_enemy_its_spell_reaches() {
    let level = room();
    let magic = magic(MagicStyle::Striker, &["fire_bolt", "harming_touch"]);
    let options = cast_options(&magic, &view(&level, 0, 5));
    assert_eq!(options.len(), 1, "the bolt reaches, the touch doesn't");
    assert_eq!(options[0].spell, 0);
    assert!(
        cast_options(&magic, &view(&level, 0, 20)).is_empty(),
        "too far"
    );
}

#[test]
fn without_mana_to_spare_it_keeps_its_heal() {
    let level = room();
    let magic = magic(MagicStyle::Generalist, &["fire_bolt", "mend"]);
    let cost = |at: usize| spell_cost(&magic.spells[at].spell, Some(&magic.skills));
    let mut seen = view(&level, 0, 4);
    seen.mana = cost(0);
    assert!(
        cast_options(&magic, &seen).is_empty(),
        "the bolt would leave no heal"
    );
    seen.hurt = 80;
    seen.mana = cost(1);
    assert_eq!(
        best(&cast_options(&magic, &seen)),
        Some((Role::HealSelf, me()))
    );
}

#[test]
fn one_that_doesnt_save_its_heal_spends_its_mana_on_its_enemy() {
    let level = room();
    let magic = magic(MagicStyle::Generalist, &["fire_bolt", "mend"]);
    let cost = |at: usize| spell_cost(&magic.spells[at].spell, Some(&magic.skills));
    let mut seen = view(&level, 0, 4);
    seen.saves = false;
    seen.mana = cost(0).max(cost(1));
    assert_eq!(
        best(&cast_options(&magic, &seen)),
        Some((Role::Harm, enemy()))
    );
    seen.hurt = 80;
    assert_eq!(
        best(&cast_options(&magic, &seen)),
        Some((Role::HealSelf, me())),
        "badly hurt, it heals with the Mana it has"
    );
}

#[test]
fn a_heal_it_can_never_cast_doesnt_stop_its_other_spells() {
    let level = room();
    let magic = magic(MagicStyle::Striker, &["fire_bolt", "mend_band"]);
    let cost = |at: usize| spell_cost(&magic.spells[at].spell, Some(&magic.skills));
    let mut seen = view(&level, 0, 4);
    seen.full = cost(0).plus(Points::whole(1));
    seen.mana = seen.full;
    assert!(cost(1) > seen.full, "the heal is too dear");
    for hurt in [0, 90] {
        seen.hurt = hurt;
        let options = cast_options(&magic, &seen);
        assert_eq!(best(&options), Some((Role::Harm, enemy())), "{hurt}");
        assert!(options.iter().all(|option| option.role == Role::Harm));
    }
}

#[test]
fn it_wards_as_a_fight_begins_but_not_again_at_once() {
    let level = room();
    let magic = magic(MagicStyle::Warder, &["ward"]);
    let mut seen = view(&level, 0, 6);
    assert_eq!(best(&cast_options(&magic, &seen)), Some((Role::Ward, me())));
    seen.memory.guarded_at = Some(seen.tick - GUARD_AGAIN / 2);
    assert!(cast_options(&magic, &seen).is_empty());
    seen.enemy = None;
    seen.memory.guarded_at = None;
    assert!(
        cast_options(&magic, &seen).is_empty(),
        "nobody to ward against"
    );
}

#[test]
fn it_heals_and_dispels_friends_in_reach() {
    let level = room();
    let magic = magic(MagicStyle::Healer, &["healing_point", "dispel_friend"]);
    let mut seen = view(&level, 0, 6);
    seen.friends = vec![(friend(), body(3), 70, false)];
    assert_eq!(
        best(&cast_options(&magic, &seen)),
        Some((Role::HealFriend, friend()))
    );
    seen.friends = vec![(friend(), body(3), 0, true)];
    assert_eq!(
        best(&cast_options(&magic, &seen)),
        Some((Role::Dispel, friend()))
    );
    seen.friends = vec![(friend(), body(25), 70, true)];
    assert!(cast_options(&magic, &seen).is_empty(), "too far");
}

#[test]
fn running_away_it_only_heals_itself() {
    let level = room();
    let magic = magic(MagicStyle::Generalist, &["fire_bolt", "mend"]);
    let mut seen = view(&level, 80, 4);
    seen.fleeing = true;
    let options = cast_options(&magic, &seen);
    assert!(options.iter().all(|option| option.role == Role::HealSelf));
    assert!(!options.is_empty());
}

/// The id of a goblin that casts in this style a spell of this role.
fn caster_id(style: MagicStyle, role: Role) -> Id {
    let grimoire = Grimoire::built_in();
    (1..100_000)
        .map(|n| Id::for_test(0xca57_0000 + n))
        .find(|&id| {
            MobMagic::of(CreatureKind::Goblin, id, &grimoire).is_some_and(|magic| {
                magic.style == style && magic.spells.iter().any(|spell| spell.roles == [role])
            })
        })
        .expect("such a goblin")
}

#[test]
fn a_striker_goblin_casts_at_the_player_it_fights() {
    use crate::entities::tests::{beside_a_mob, run};
    use crate::entities::{ATTACK_GAP, Doing};

    let mut test = beside_a_mob(CreatureKind::Goblin, 4);
    let player = test.client.entity_id();
    let id = caster_id(MagicStyle::Striker, Role::Harm);
    let population = test.world.populations.0.values_mut().next().unwrap();
    let mob = &mut population.mobs[0];
    mob.id = id;
    let last_seen = mob.position;
    mob.doing = Doing::Going {
        after: player,
        last_seen,
        gap: ATTACK_GAP,
    };
    let tick = test.world.action_clock.ticks();
    population.due.insert((tick, id));
    let (mut cast, mut at_player) = (false, false);
    for _ in 0..200 {
        run(&mut test, 1);
        cast |= test.world.populations.4.casting(id);
        let acted = test.world.acted.iter();
        at_player |= acted
            .filter(|one| one.who == id)
            .any(|one| one.target == Some(player));
    }
    assert!(cast, "it cast a spell at some point");
    assert!(at_player, "at the player");
    let mob = crate::entities::tests::the_mob(&test);
    let scored = mob
        .scores
        .options
        .iter()
        .any(|option| matches!(option.choice, Choice::Cast { at, .. } if at == player));
    assert!(scored, "a cast at the player was among its choices");
}
