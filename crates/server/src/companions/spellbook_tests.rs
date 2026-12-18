//! Hirelings' spellbooks (companions' home plan PR 5): written once from
//! the spells their job rolls and saved, none for pets, cast from by their
//! own sheet, so only what their Magic skills unlock.

use shared::companion::{CompanionKind, Job};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::rng::Seed;
use shared::skill::SkillId;
use shared::spell::Spellbook;

use super::tests::{kept, mob, with_wolf};
use super::{Rolled, give};
use crate::connections::tests::TestClient;

/// A player in a castle with a hireling hired as a Healer beside them.
fn with_healer() -> (TestClient, Id) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(9));
    let given = (rolled, CompanionKind::Hireling, "Mae".to_owned());
    let id = give(&mut test.client, &test.world, given, None).expect("given");
    for kept in &mut test.client.companions.kept {
        kept.save.companion.job = Some(Job::Healer);
    }
    kept(&mut test);
    (test, id)
}

fn saved(test: &TestClient, id: Id) -> Option<Spellbook> {
    let kept = test.client.companions.kept.iter();
    kept.map(|kept| &kept.save)
        .find(|save| save.companion.id == id)
        .and_then(|save| save.spellbook.clone())
}

#[test]
fn a_hireling_writes_its_rolled_spells_once_and_casts_from_them() {
    let (mut test, id) = with_healer();
    let book = saved(&test, id).expect("a spellbook");
    assert!(!book.is_empty());
    let grimoire = &test.world.populations.5;
    let magic = mob(&test, id).unwrap().magic(grimoire).expect("it casts");
    let designs: Vec<_> = book.iter().map(|kept| kept.spell.clone()).collect();
    assert!(
        magic
            .spells
            .iter()
            .all(|known| designs.contains(&known.spell))
    );
    kept(&mut test);
    assert_eq!(saved(&test, id), Some(book));
}

#[test]
fn without_the_magic_to_cast_them_it_casts_nothing() {
    let (mut test, id) = with_healer();
    let magic = SkillId::find("magic").unwrap();
    let (place, _) = test.world.escortee_at(id).unwrap();
    let population = test.world.populations.0.get_mut(&place).unwrap();
    let hireling = population.mobs.iter_mut().find(|mob| mob.id == id).unwrap();
    let tie = hireling.companion_mut().unwrap();
    let mut sheet = tie.skills.clone().unwrap();
    // At Magic 0% no where is unlocked: only spells cast on itself remain.
    sheet.set_percent(magic, 0);
    tie.skills = Some(sheet);
    let grimoire = &test.world.populations.5;
    let cast = mob(&test, id).unwrap().magic(grimoire);
    let wheres = |spell: &shared::spell::Spell| spell.first_where().map(|step| step.place);
    for known in cast.iter().flat_map(|magic| magic.spells.iter()) {
        assert!(wheres(&known.spell).is_none(), "{}", known.key);
    }
}

#[test]
fn a_pet_has_no_spellbook() {
    let (test, id) = with_wolf();
    assert_eq!(saved(&test, id), None);
}
