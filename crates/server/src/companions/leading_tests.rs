//! Leading practised once every 2 minutes a hireling is along.

use shared::companion::CompanionKind;
use shared::creature::CreatureKind;
use shared::rng::Seed;
use shared::skill::SkillId;

use super::leading::{LEAD_TICKS, practise_leading};
use super::{Rolled, give};
use crate::connections::tests::TestClient;

#[test]
fn leading_is_practised_every_two_minutes_with_a_hireling_along() {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(11));
    let given = (rolled, CompanionKind::Hireling, "Tom".to_owned());
    give(&mut test.client, &test.world, given, None).expect("given");
    let skill = SkillId::find("social/leading").unwrap();
    let practice = |test: &TestClient| test.client.sheet.skills.practice(skill);
    let before = practice(&test);
    practise_leading(&mut test.client, 1_000);
    practise_leading(&mut test.client, 1_000 + LEAD_TICKS - 1);
    assert_eq!(practice(&test), before);
    practise_leading(&mut test.client, 1_000 + LEAD_TICKS);
    let once = practice(&test);
    assert!(once > before);
    // Kept at the inn, the clock stops and starts again.
    test.client.companions.kept[0].save.at_inn = true;
    practise_leading(&mut test.client, 1_000 + 2 * LEAD_TICKS);
    assert_eq!(test.client.companions.led_since, None);
    test.client.companions.kept[0].save.at_inn = false;
    practise_leading(&mut test.client, 1_000 + 2 * LEAD_TICKS);
    practise_leading(&mut test.client, 1_000 + 3 * LEAD_TICKS - 1);
    assert_eq!(practice(&test), once);
}
