//! Wheres in a row, each leading on from every hit of the last: what is
//! told, and worked through, stays within `cast/spread.rs`'s limits.

use shared::protocol::{ClientMessage, MissileNews, ServerMessage, SpellNews, SpellbookAsk};
use shared::spell::{Effect, Filters, Spell, Step, Where, WherePart};

use super::missile_tests::four_cells_off;
use super::tests::{received, run};
use crate::connections::tests::TestClient;

/// `steps` steps of these wheres merged, then a Light.
fn chain(steps: usize, wheres: &[Where]) -> Spell {
    let parts: Vec<WherePart> = (wheres.iter())
        .map(|&place| WherePart { place, count: 1 })
        .collect();
    let mut all = vec![Step::merged(&parts, Filters::NONE).unwrap(); steps];
    all.push(Step::effects(&[(Effect::Light, 1)]));
    Spell::new(all)
}

/// Casts it with all the Magic and Mana it takes: how many wheres the
/// player was told of, and whether it reached its effects.
fn told_of(test: &mut TestClient, spell: &Spell) -> (usize, bool) {
    test.client.sheet.skills.set_all(100);
    test.client.sheet.vitals.fill();
    let ask = SpellbookAsk::CastDesign {
        spell: spell.clone(),
        target: None,
    };
    let mut told = test.send(&[ClientMessage::Spellbook(ask)]);
    for _ in 0..40 {
        run(test, 1, false);
        told.extend(received(test));
    }
    let wheres = (told.iter())
        .filter(|message| matches!(message, ServerMessage::Spell(SpellNews::Where(_))))
        .count();
    let landed = (told.iter())
        .any(|message| matches!(message, ServerMessage::Spell(SpellNews::Landed { .. })));
    (wheres, landed)
}

#[test]
fn the_longest_spell_of_the_most_hits_lands() {
    let (mut test, _) = four_cells_off();
    let mut spell = chain(9, &[Where::Touch; 5]);
    // Spread wide by its first step, then led on by all the rest.
    let ring = [Where::Surround, Where::Surround, Where::Surround];
    spell.steps[0] = chain(1, &ring).steps[0].clone();
    let (wheres, landed) = told_of(&mut test, &spell);
    assert!(landed, "the Light still lands");
    // At most 200 drawn a step, of the thousands there would be.
    assert!((1000..=9 * 200).contains(&wheres), "{wheres}");
}

#[test]
fn only_so_many_missiles_of_a_step_are_told_of() {
    let (mut test, _) = four_cells_off();
    test.client.sheet.skills.set_all(100);
    test.client.sheet.vitals.fill();
    let mut spell = chain(2, &[Where::Missile]);
    let ring = [Where::Surround, Where::Surround, Where::Surround];
    spell.steps[0] = chain(1, &ring).steps[0].clone();
    let ask = SpellbookAsk::CastDesign {
        spell,
        target: None,
    };
    let mut told = test.send(&[ClientMessage::Spellbook(ask)]);
    for _ in 0..80 {
        run(&mut test, 1, false);
        told.extend(received(&mut test));
    }
    let count = |wanted: fn(&MissileNews) -> bool| {
        let news = told.iter().filter_map(|message| match message {
            ServerMessage::Missile(news) => Some(news),
            _ => None,
        });
        news.filter(|news| wanted(news)).count()
    };
    let flying = count(|news| matches!(news, MissileNews::Flying { .. }));
    let landed = count(|news| matches!(news, MissileNews::Landed { .. }));
    assert!((1..=200).contains(&flying), "{flying}");
    assert_eq!(flying, landed, "each told of is told of as it lands");
    let done = (told.iter())
        .any(|message| matches!(message, ServerMessage::Spell(SpellNews::Landed { .. })));
    assert!(done, "the Light still lands");
}
