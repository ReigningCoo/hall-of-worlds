//! Defend's recharge as the client sees it.

use super::*;
use shared::combat::defend;
use shared::creature::CreatureKind;
use shared::energy::ACTION_TICKS_PER_SECOND;

fn sheet_defended_at(tick: u64) -> Sheet {
    let mut sheet = Sheet::default();
    sheet.effects.0 = defend(tick, None, CreatureKind::Human).to_vec();
    sheet
}

#[test]
fn it_recharges_by_the_servers_tick() {
    let sheet = sheet_defended_at(100);
    let mut clock = ServerTick::default();
    assert!(
        recharged(&sheet, &clock, 0.0),
        "no tick yet: the server checks"
    );
    clock.set(100, 0.0);
    assert!(!recharged(&sheet, &clock, 0.0));
    assert!((recharge_left(&sheet, &clock, 0.0) - 1.0).abs() < 1e-6);
    let seconds = |ticks: f64| ticks / ACTION_TICKS_PER_SECOND;
    assert!((recharge_left(&sheet, &clock, seconds(60.0)) - 0.5).abs() < 1e-6);
    assert!(recharged(&sheet, &clock, seconds(120.0)));
    assert_eq!(recharge_left(&sheet, &clock, seconds(120.0)), 0.0);
}
