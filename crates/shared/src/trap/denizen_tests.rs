//! How denizens meet their own traps.

use super::*;
use crate::id::Id;
use crate::item::Quality;

fn id(n: u128) -> Id {
    Id::for_test(n)
}

fn trap(device: Device, setter: Setter) -> SetTrap {
    let at = TrapAt::Cell { x: 0, y: 0 };
    SetTrap::new(
        id(1),
        TrapPiece::Device(device),
        at,
        Quality::Common,
        setter,
    )
}

fn site(device: Device) -> SetTrap {
    trap(device, Setter::Site)
}

fn no_keys(_: Id) -> bool {
    false
}

#[test]
fn snares_and_alarms_are_walked_over() {
    assert_eq!(site(Device::Snare).denizen_way(no_keys), DenizenWay::Passes);
    assert_eq!(site(Device::Alarm).denizen_way(no_keys), DenizenWay::Passes);
    assert!(!site(Device::Snare).denizen_avoids((70_000, false), true, no_keys));
}

#[test]
fn pits_and_spikes_are_kept_off_unless_too_light_or_safe() {
    let pit = site(Device::Pit { spikes: false });
    assert_eq!(pit.denizen_way(no_keys), DenizenWay::Avoids);
    assert!(pit.denizen_avoids((70_000, false), true, no_keys));
    // Too light to set it off, floating over it, or safe now: no need.
    assert!(!pit.denizen_avoids((400, false), true, no_keys));
    assert!(!pit.denizen_avoids((70_000, true), true, no_keys));
    assert!(!pit.denizen_avoids((70_000, false), false, no_keys));
}

#[test]
fn levers_and_holes_are_worked_and_keys_turned() {
    let mut spikes = site(Device::Spikes);
    spikes.safety = Some(Safety::new(SafetyKind::Lever, (1, 0)));
    assert_eq!(spikes.denizen_way(no_keys), DenizenWay::Works(Work::Pull));
    spikes.safety = Some(Safety::new(SafetyKind::Hole, (1, 0)));
    assert_eq!(spikes.denizen_way(no_keys), DenizenWay::Works(Work::Push));
    let lock = id(9);
    spikes.safety = Some(Safety::new(SafetyKind::Lock(lock), (0, 0)));
    assert_eq!(spikes.denizen_way(no_keys), DenizenWay::Avoids);
    let carries = |key| key == lock;
    assert_eq!(
        spikes.denizen_way(carries),
        DenizenWay::Works(Work::Turn(lock))
    );
    spikes.safety = Some(Safety::new(SafetyKind::HeatCatch, (1, 0)));
    assert_eq!(spikes.denizen_way(no_keys), DenizenWay::Avoids);
}

#[test]
fn a_characters_trap_is_a_strangers() {
    let snare = trap(Device::Snare, Setter::Character(id(5)));
    assert_eq!(snare.denizen_way(no_keys), DenizenWay::Stranger);
    let pit = trap(Device::Pit { spikes: false }, Setter::Character(id(5)));
    assert!(!pit.denizen_avoids((70_000, false), true, no_keys));
}
