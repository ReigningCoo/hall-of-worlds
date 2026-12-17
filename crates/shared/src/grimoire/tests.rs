use super::*;
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::spell::check;

/// Mobs of this kind with ids 0 to `count`, and their magic.
fn rolled(kind: CreatureKind, count: u128) -> Vec<(Id, Option<MobMagic>)> {
    let grimoire = Grimoire::built_in_ref();
    (0..count)
        .map(|n| {
            let id = Id::for_test(n);
            (id, MobMagic::of(kind, id, grimoire))
        })
        .collect()
}

#[test]
fn the_built_in_grimoire_reads_and_covers_every_role() {
    let grimoire = Grimoire::built_in();
    assert!(grimoire.len() >= 20);
    for role in Role::ALL {
        assert!(grimoire.with_role(role).count() >= 2, "{role:?}");
    }
}

#[test]
fn every_style_likes_something_it_can_cast_at_the_least_magic() {
    let mut skills = crate::skill::Skills::default();
    let magic = crate::skill::SkillId::find("magic").unwrap();
    skills.set_percent(magic, LEAST_MAGIC_PERCENT);
    for (style, _) in MagicStyle::ROLLED {
        let castable = Grimoire::built_in_ref()
            .iter()
            .filter(|spell| style.likes(&spell.roles) > 0)
            .filter(|spell| check(&spell.spell, Some(&skills)).is_ok())
            .count();
        assert!(castable >= 2, "{style:?}");
    }
}

#[test]
fn every_known_spell_passes_the_check_for_the_skills_given() {
    for kind in CASTER_KINDS {
        for (id, magic) in rolled(kind, 2000) {
            let Some(magic) = magic else { continue };
            assert!(!magic.spells.is_empty());
            assert!((LEAST_MAGIC_PERCENT..=MOST_MAGIC_PERCENT).contains(&magic.magic_percent));
            for spell in &magic.spells {
                let checked = check(&spell.spell, Some(&magic.skills));
                assert_eq!(checked, Ok(()), "{kind:?} {id} {}", spell.key);
            }
        }
    }
}

#[test]
fn every_grimoire_spell_is_known_by_some_mob() {
    let mut known = std::collections::BTreeSet::new();
    for kind in CASTER_KINDS {
        for (_, magic) in rolled(kind, 4000) {
            known.extend(magic.into_iter().flat_map(|m| m.spells).map(|s| s.key));
        }
    }
    for spell in Grimoire::built_in_ref().iter() {
        assert!(known.contains(&spell.key), "{}", spell.key);
    }
}

#[test]
fn only_the_caster_kinds_cast_and_about_as_often_as_their_chance() {
    assert_eq!(caster_permille(CreatureKind::Wolf), 0);
    assert!(
        rolled(CreatureKind::Human, 500)
            .iter()
            .all(|(_, m)| m.is_none())
    );
    for kind in CASTER_KINDS {
        let permille = caster_permille(kind);
        assert!(permille > 0, "{kind:?}");
        let casters = rolled(kind, 4000)
            .iter()
            .filter(|(_, m)| m.is_some())
            .count();
        let expected = permille as usize * 4;
        assert!(
            casters.abs_diff(expected) < 120,
            "{kind:?} {casters} {expected}"
        );
    }
}

#[test]
fn a_mobs_magic_is_the_same_every_time() {
    let grimoire = Grimoire::built_in_ref();
    for n in 0..200 {
        let id = Id::for_test(n);
        let kind = CreatureKind::Goblin;
        assert_eq!(
            MobMagic::of(kind, id, grimoire),
            MobMagic::of(kind, id, grimoire)
        );
    }
}

#[test]
fn a_mod_replaces_a_spell_by_key_and_bad_ones_are_refused() {
    let text =
        r#"[(key: "fire_bolt", roles: [Harm], spell: (steps: [Effects((effects: [(Fire, 2)]))]))]"#;
    let mut grimoire = Grimoire::built_in();
    let before = grimoire.len();
    assert_eq!(grimoire.merge(Grimoire::read(text).unwrap()), 1);
    assert_eq!(grimoire.len(), before);
    let refused = [
        r#"[(key: "Bad", roles: [Harm], spell: (steps: [Effects((effects: [(Fire, 1)]))]))]"#,
        r#"[(key: "none", roles: [], spell: (steps: [Effects((effects: [(Fire, 1)]))]))]"#,
        r#"[(key: "twice", roles: [Harm, Harm], spell: (steps: [Effects((effects: [(Fire, 1)]))]))]"#,
        r#"[(key: "empty", roles: [Harm], spell: (steps: []))]"#,
    ];
    for text in refused {
        assert!(Grimoire::read(text).is_err(), "{text}");
    }
}

#[test]
fn drider_casters_hex_and_centaur_casters_ward() {
    for (kind, style) in [
        (CreatureKind::Drider, MagicStyle::Hexer),
        (CreatureKind::Centaur, MagicStyle::Warder),
    ] {
        let casters: Vec<MobMagic> = rolled(kind, 2000)
            .into_iter()
            .filter_map(|(_, magic)| magic)
            .collect();
        assert!(!casters.is_empty(), "{kind:?}");
        assert!(casters.iter().all(|magic| magic.style == style), "{kind:?}");
    }
}

#[test]
fn a_spell_job_always_casts_in_its_style_with_a_spell_of_its_role() {
    let grimoire = Grimoire::built_in_ref();
    let jobs = [
        (MagicStyle::Healer, Role::HealFriend),
        (MagicStyle::Striker, Role::Harm),
        (MagicStyle::Warder, Role::Ward),
    ];
    for (style, role) in jobs {
        for n in 0..200 {
            let id = Id::for_test(n);
            let magic = MobMagic::of_job(CreatureKind::Human, (style, role), id, grimoire);
            let magic = magic.expect("a spell job always casts");
            assert_eq!(magic.style, style);
            assert!(magic.spells[0].roles.contains(&role), "{style:?} {n}");
            let again = MobMagic::of_job(CreatureKind::Human, (style, role), id, grimoire);
            assert_eq!(again, Some(magic));
        }
    }
}
