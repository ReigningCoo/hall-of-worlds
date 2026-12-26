//! What each bot is given to fight with: a middling player's kit and skills
//! for its style, so an ordinary mob should lose most fair fights, but not at
//! once.

use shared::creature::Size;
use shared::grimoire::{Grimoire, Role};
use shared::id::Id;
use shared::item::{Item, ItemKind};
use shared::item_form::{ItemForm, Limits, give_commission};
use shared::ranged::{Ammo, AmmoMake, Design, Head, roll_ammo, roll_design};
use shared::rng::Seed;
use shared::skill::SkillId;
use shared::spell::Spell;

use super::bot::Style;

/// How skilled a bot is with what it fights with, in percent, unless told
/// otherwise (`play`'s `skill=`).
pub(super) const SKILL: u32 = 40;
/// How much less with Defence and the like.
const LESS_DEFENCE: u32 = 10;
/// A sheaf and a half of arrows.
pub(super) const ARROWS: u32 = 36;

/// A bot's kit: the items, which of them to hold, its skills, and a
/// caster's spell.
pub(super) struct Kit {
    pub items: Vec<Item>,
    pub held: Vec<Id>,
    pub skills: Vec<(SkillId, u32)>,
    pub spell: Option<Spell>,
}

/// The kit for `style`, its items' ids from `seed`, with `skill` percent.
pub(super) fn kit(style: Style, seed: Seed, skill: u32) -> Kit {
    let mut kit = Kit {
        items: Vec::new(),
        held: Vec::new(),
        skills: Vec::new(),
        spell: None,
    };
    let mut ids = (1u128..).map(|n| Id::for_test(u128::from(seed.value()) << 16 | n));
    let mut id = move || ids.next().expect("ids enough");
    match style {
        Style::Rusher => sword(&mut kit, id(), skill),
        Style::Archer => bow(&mut kit, (id(), id()), seed, skill),
        Style::Caster => {
            sword(&mut kit, id(), skill);
            magic(&mut kit, skill);
        }
        Style::Watcher | Style::Walker => {}
    }
    kit
}

/// An arming sword, held, and the skill to use it.
fn sword(kit: &mut Kit, id: Id, percent: u32) {
    let mut sword = Item::new(id, ItemKind::Sword);
    if !give_commission(&mut sword, "Arming Sword", Size::Medium, &Limits::NONE) {
        return;
    }
    let weapon = shared::combat::Weapon::of(&sword);
    let skills = weapon.map(|weapon| {
        (
            weapon.attack_skill(shared::creature::CreatureKind::Human),
            weapon.defence_skill(),
        )
    });
    if let Some((attack, defence)) = skills {
        kit.skills.extend(attack.map(|skill| (skill, percent)));
        kit.skills
            .extend(defence.map(|skill| (skill, percent.saturating_sub(LESS_DEFENCE))));
    }
    kit.held.push(id);
    kit.items.push(sword);
}

/// A longbow, held, a quiver's worth of arrows, and the skill to shoot.
fn bow(kit: &mut Kit, (bow_id, arrows_id): (Id, Id), seed: Seed, percent: u32) {
    let mut rng = seed.derive("arena bow").rng();
    let Some(form) = roll_design(&mut rng, Design::Longbow, Size::Medium, None) else {
        return;
    };
    kit.skills
        .extend(form.skill().map(|skill| (skill, percent)));
    let mut bow = Item::new(bow_id, form.family().kind());
    bow.form = Some(ItemForm::Ranged(form));
    let make = AmmoMake {
        ammo: Ammo::Arrow,
        head: Some(Head::Bodkin),
        damaged: false,
    };
    let mut arrows = Item::new(arrows_id, ItemKind::Arrow);
    arrows.form = roll_ammo(&mut rng, ItemKind::Arrow, Some(make), None).map(ItemForm::Ammo);
    arrows.count = ARROWS;
    kit.held.push(bow_id);
    kit.items.extend([bow, arrows]);
}

/// The first harmful spell in the grimoire, and the skills to cast it.
fn magic(kit: &mut Kit, percent: u32) {
    let grimoire = Grimoire::built_in_ref();
    let Some(harm) = grimoire.with_role(Role::Harm).next() else {
        return;
    };
    kit.skills
        .extend(SkillId::find("magic").map(|magic| (magic, percent)));
    kit.skills
        .extend(harm.skills_used().into_iter().map(|skill| (skill, percent)));
    kit.spell = Some(harm.spell.clone());
}
