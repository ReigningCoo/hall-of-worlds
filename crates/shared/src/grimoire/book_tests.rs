use super::*;
use crate::companion::Job;
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::skill::{SkillId, Skills};
use crate::spell::{Effect, Filters, Spell, Spellbook, Step, Where, heal_spell, healing_missile};

fn healer(n: u128) -> MobMagic {
    let style = Job::Healer.magic().unwrap();
    MobMagic::of_job(
        CreatureKind::Human,
        style,
        Id::for_test(n),
        Grimoire::built_in_ref(),
    )
    .expect("a healer always casts")
}

#[test]
fn a_book_written_from_rolled_magic_casts_the_same_spells() {
    let grimoire = Grimoire::built_in_ref();
    for n in 0..30 {
        let magic = healer(n);
        let book = book_of(&magic);
        assert_eq!(book.len(), magic.spells.len());
        let read = MobMagic::from_book(&book, magic.style, &magic.skills, grimoire).unwrap();
        let keys = |m: &MobMagic| m.spells.iter().map(|s| s.key.clone()).collect::<Vec<_>>();
        assert_eq!(keys(&read), keys(&magic), "{n}");
        assert_eq!(read.spells, magic.spells);
        assert_eq!(read.magic_percent, magic.magic_percent);
    }
}

#[test]
fn spells_its_magic_skills_dont_unlock_are_left_out() {
    let grimoire = Grimoire::built_in_ref();
    let mut book = Spellbook::empty();
    let point = Spell::new(vec![
        Step::at(Where::Point, 1),
        Step::effects(&[(Effect::Heal, 1)]),
    ]);
    let mut skilled = Skills::default();
    skilled.set_percent(SkillId::find("magic").unwrap(), 100);
    book.store(point, None, Some(&skilled)).unwrap();
    book.store(heal_spell(), None, Some(&skilled)).unwrap();
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find("magic").unwrap(), 1);
    let magic = MobMagic::from_book(&book, MagicStyle::Healer, &skills, grimoire).unwrap();
    assert_eq!(magic.spells.len(), 1);
    assert_eq!(magic.spells[0].spell, heal_spell());
    assert!(
        MobMagic::from_book(&Spellbook::empty(), MagicStyle::Healer, &skills, grimoire).is_none()
    );
}

#[test]
fn roles_are_read_from_a_design_the_grimoire_lacks() {
    assert_eq!(design_roles(&heal_spell()), vec![Role::HealSelf]);
    assert_eq!(design_roles(&healing_missile()), vec![Role::HealFriend]);
    let fire = Spell::new(vec![
        Step::at(Where::Missile, 1),
        Step::effects(&[(Effect::Fire, 2)]),
    ]);
    assert_eq!(design_roles(&fire), vec![Role::Harm]);
    let cursed = Spell::new(vec![Step::effects(&[(Effect::Curse, 1)])]);
    assert_eq!(design_roles(&cursed), vec![Role::Weaken]);
    let lift = Spell::new(vec![Step::effects(&[
        (Effect::Void, 1),
        (Effect::Curse, 1),
    ])]);
    assert_eq!(design_roles(&lift), vec![Role::Dispel]);
    let mut ward_friends = Spell::new(vec![
        Step::at(Where::Touch, 1),
        Step::effects(&[(Effect::Warding, 1), (Effect::Heal, 1)]),
    ]);
    if let Step::Where(step) = &mut ward_friends.steps[0] {
        step.filters = Filters {
            caster: true,
            friend: true,
            enemy: false,
        };
    }
    assert_eq!(
        design_roles(&ward_friends),
        vec![Role::HealSelf, Role::HealFriend, Role::Ward]
    );
}

#[test]
fn a_grimoire_design_keeps_the_grimoires_roles() {
    let grimoire = Grimoire::built_in_ref();
    for known in grimoire.iter() {
        assert_eq!(
            roles_of(&known.spell, grimoire),
            known.roles,
            "{}",
            known.key
        );
    }
}
