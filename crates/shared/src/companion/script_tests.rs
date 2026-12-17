use super::{Kit, Lack, Script, ScriptDef};
use crate::grimoire::{MagicStyle, Role};
use crate::item::ItemKind;
use crate::sheet::{Attribute, Attributes};

fn kit(gear: &[ItemKind], roles: &[Role]) -> Kit {
    Kit::of(
        &Attributes::default(),
        gear.iter().copied(),
        roles.iter().copied(),
    )
}

#[test]
fn each_kit_suits_its_own_script() {
    assert_eq!(kit(&[ItemKind::Bow], &[]).suits(), Script::Archer);
    assert_eq!(
        kit(&[ItemKind::Shield, ItemKind::Mace], &[]).suits(),
        Script::Guardian
    );
    assert_eq!(kit(&[ItemKind::Dagger], &[]).suits(), Script::Skirmisher);
    assert_eq!(kit(&[ItemKind::Axe], &[]).suits(), Script::Berserker);
    assert_eq!(kit(&[], &[]).suits(), Script::Guardian);
    assert_eq!(
        kit(&[ItemKind::Bow], &[Role::HealFriend]).suits(),
        Script::Healer
    );
    assert_eq!(kit(&[ItemKind::Axe], &[Role::Harm]).suits(), Script::Caster);
}

#[test]
fn harmful_spells_beat_a_bow_only_for_a_thinker() {
    let mut attributes = Attributes::default();
    let archer = Kit::of(&attributes, [ItemKind::Bow], [Role::Weaken]);
    assert_eq!(archer.suits(), Script::Archer);
    let strength = attributes.get(Attribute::Strength);
    attributes.set(Attribute::Intellect, strength + 1);
    let caster = Kit::of(&attributes, [ItemKind::Bow], [Role::Weaken]);
    assert!(caster.thinker);
    assert_eq!(caster.suits(), Script::Caster);
}

#[test]
fn a_script_lacking_what_it_needs_says_why_and_falls_back() {
    let fighter = kit(&[ItemKind::Sword], &[]);
    assert_eq!(fighter.lacks(Script::Archer), Some(Lack::RangedWeapon));
    assert_eq!(fighter.lacks(Script::Healer), Some(Lack::HealingSpell));
    assert_eq!(fighter.lacks(Script::Caster), Some(Lack::HarmfulSpell));
    assert_eq!(fighter.lacks(Script::Skirmisher), Some(Lack::LightBlade));
    assert_eq!(fighter.lacks(Script::Guardian), None);
    assert_eq!(fighter.lacks(Script::Berserker), None);
    assert_eq!(fighter.script_now(Some(Script::Archer)), Script::Berserker);
    assert_eq!(fighter.script_now(Some(Script::Guardian)), Script::Guardian);
    assert_eq!(fighter.script_now(None), Script::Berserker);
    assert_eq!(Lack::RangedWeapon.words(), "no ranged weapon");
}

#[test]
fn scripts_shift_courage_within_its_bounds() {
    assert_eq!(ScriptDef::of(Script::Berserker).courage_with(10), 100);
    assert_eq!(ScriptDef::of(Script::Healer).courage_with(10), 0);
    assert_eq!(ScriptDef::of(Script::Guardian).courage_with(50), 65);
    assert_eq!(ScriptDef::of(Script::Skirmisher).courage_with(50), 50);
}

#[test]
fn every_script_has_its_row() {
    for script in Script::ALL {
        let def = script.def();
        assert_eq!(def, ScriptDef::of(script));
        assert_eq!(def.fearless, script == Script::Berserker);
    }
    assert_eq!(Script::Healer.def().style, MagicStyle::Healer);
    assert!(Script::Archer.def().keeps_range && !Script::Guardian.def().keeps_range);
    assert_eq!(Script::Guardian.def().leash, Some(3));
    assert_eq!(Script::Skirmisher.def().flank, 30);
}

#[test]
fn a_kit_follows_new_gear_keeping_its_spells() {
    let archer = kit(&[ItemKind::Bow], &[Role::HealFriend]);
    let now = archer.with_gear([ItemKind::Shield, ItemKind::Mace]);
    assert!(!now.ranged && now.shield && now.heavy && now.heals);
    assert!(!archer.with_gear([]).ranged);
}

#[test]
fn warding_spells_make_a_warder_only_needing_them() {
    let warder = kit(&[], &[Role::Ward]);
    assert!(warder.wards);
    assert_eq!(warder.lacks(Script::Warder), None);
    assert_eq!(
        kit(&[], &[]).lacks(Script::Warder),
        Some(Lack::WardingSpell)
    );
    // Only a thinker with nothing to shoot takes it up by itself.
    assert_eq!(warder.suits(), Script::Guardian);
    let mut attributes = Attributes::default();
    attributes.set(
        Attribute::Intellect,
        attributes.get(Attribute::Strength) + 1,
    );
    let thinker = Kit::of(&attributes, [], [Role::Bless]);
    assert_eq!(thinker.suits(), Script::Warder);
    assert_eq!(ScriptDef::of(Script::Warder).style, MagicStyle::Warder);
}
