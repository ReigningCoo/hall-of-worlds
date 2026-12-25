use shared::protocol::{ClientMessage, SpellbookAsk};
use shared::spell::{Effect, Spell, Step};

use crate::connections::tests::TestClient;
use crate::entities::keep_wild_areas;

/// A spell wound up in the wilderness goes on when the player's live area
/// becomes another: it is lost only by leaving the wilderness.
#[test]
fn a_spell_goes_on_as_areas_change() {
    let mut test = TestClient::new();
    test.time_passes = false;
    test.send(&[ClientMessage::Down]);
    keep_wild_areas(std::slice::from_mut(&mut test.client), &mut test.world);
    test.client.sheet.skills.set_all(100);
    test.client.sheet.vitals.fill();
    let spell = Spell::new(vec![Step::effects(&[(Effect::Light, 1)])]);
    let ask = SpellbookAsk::CastDesign {
        spell,
        target: None,
    };
    test.send(&[ClientMessage::Spellbook(ask)]);
    let place = |test: &TestClient| test.client.casting.running.as_ref().unwrap().place;
    let now = |test: &TestClient| test.client.visit.as_ref().map(|visit| visit.population());
    let before = now(&test);
    assert_eq!(place(&test), before);
    // Their area goes, and they are given a new one.
    test.client.visit.as_mut().unwrap().set_wild_area(0);
    keep_wild_areas(std::slice::from_mut(&mut test.client), &mut test.world);
    assert_ne!(now(&test), before);
    assert_eq!(place(&test), now(&test));
}
