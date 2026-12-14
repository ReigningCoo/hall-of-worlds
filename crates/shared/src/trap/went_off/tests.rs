use super::super::{Device, Safe, SetTrap, Setter, TrapAt, TrapPiece};
use super::REARM_MS;
use crate::id::Id;
use crate::item::Quality;

fn set(device: Device) -> SetTrap {
    let at = TrapAt::Cell { x: 1, y: 1 };
    let piece = TrapPiece::Device(device);
    SetTrap::new(Id::for_test(1), piece, at, Quality::Common, Setter::Site)
}

#[test]
fn a_snare_is_spent_and_seen() {
    let mut trap = set(Device::Snare);
    trap.went_off(1_000);
    assert!(trap.spent && !trap.hidden);
}

#[test]
fn spikes_arm_again_by_themselves() {
    let mut trap = set(Device::Spikes);
    trap.went_off(1_000);
    assert!(!trap.spent);
    assert_eq!(trap.safe, Safe::Until(1_000 + REARM_MS));
    assert!(!trap.is_ready(1_000 + REARM_MS - 1));
}

#[test]
fn an_alarm_stays_hidden_and_an_arrow_trap_runs_out() {
    let mut alarm = set(Device::Alarm);
    alarm.went_off(0);
    assert!(alarm.hidden);
    let mut arrows = set(Device::ArrowTrap);
    arrows.arrows = 1;
    arrows.went_off(0);
    assert!(arrows.spent && arrows.arrows == 0);
}

#[test]
fn a_trigger_is_left_as_it_was() {
    let piece = TrapPiece::Trigger(super::super::TriggerItem::Tripwire);
    let at = TrapAt::Cell { x: 0, y: 0 };
    let mut wire = SetTrap::new(Id::for_test(1), piece, at, Quality::Common, Setter::Site);
    let before = wire.clone();
    wire.went_off(0);
    assert_eq!(wire, before);
}
