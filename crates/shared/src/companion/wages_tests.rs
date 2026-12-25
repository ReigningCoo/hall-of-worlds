use super::morale_rules::{
    KNOCKED_OUT_FALL, MISSED_WAGE, courage_with, gear_taken_fall, gift_raise, knocked_out_fall,
};
use super::*;
use crate::companion::board::DAY_MINUTES;
use crate::id::Id;
use crate::lang::{Args, Lang, Language};
use crate::protocol::CharacterId;

fn hireling(wage: u32, share: u8) -> Companion {
    let owner = CharacterId(Id::for_test(1));
    Companion::hireling(Id::for_test(2), owner, "Tom".into(), Pay::new(wage, share))
}

#[test]
fn a_day_is_due_once_its_minutes_are_worked() {
    let mut tom = hireling(40, 0);
    assert_eq!(tom.work(DAY_MINUTES as u32 - 1), 0);
    assert_eq!(tom.work(1), 1);
    assert_eq!(tom.worked, 0);
    assert_eq!(tom.work(DAY_MINUTES as u32 * 2 + 5), 2);
    assert_eq!(tom.worked, 5);
}

#[test]
fn pets_and_escortees_are_never_due() {
    let owner = CharacterId(Id::for_test(1));
    let mut pet = Companion::pet(Id::for_test(3), owner, "Rex".into());
    let mut escort = Companion::escort(Id::for_test(4), owner, "Ann".into());
    assert_eq!(pet.work(DAY_MINUTES as u32 * 3), 0);
    assert_eq!(escort.work(DAY_MINUTES as u32 * 3), 0);
}

#[test]
fn a_kept_hireling_takes_half_and_the_share_owed_comes_with_the_wage() {
    let mut tom = hireling(41, 25);
    tom.owe_share(7);
    assert_eq!(tom.due(false), 48);
    assert_eq!(tom.due(true), 21 + 7);
    tom.paid();
    assert_eq!(tom.due(false), 41);
}

#[test]
fn a_missed_wage_lowers_morale_and_keeps_the_share_owed() {
    let mut tom = hireling(40, 10);
    tom.owe_share(3);
    let before = tom.morale.value();
    tom.missed();
    assert_eq!(tom.morale.value(), before - MISSED_WAGE);
    assert_eq!(tom.owed_share, 3);
}

#[test]
fn shares_never_take_more_than_was_picked_up() {
    assert_eq!(shares_of(100, &[50, 25]), [50, 25]);
    assert_eq!(shares_of(100, &[50, 50, 50]), [50, 50, 0]);
    assert_eq!(shares_of(9, &[10]), [0]);
    assert_eq!(shares_of(100, &[90]), [50], "at most MOST_SHARE");
}

#[test]
fn knocked_out_falls_more_when_the_owner_held_back() {
    assert_eq!(knocked_out_fall(1000, true), KNOCKED_OUT_FALL);
    assert_eq!(knocked_out_fall(0, false), KNOCKED_OUT_FALL);
    assert_eq!(knocked_out_fall(400, false), KNOCKED_OUT_FALL + 10);
    assert_eq!(knocked_out_fall(5000, false), KNOCKED_OUT_FALL + 25);
}

#[test]
fn gifts_raise_morale_by_their_worth_against_the_wage_to_the_cap() {
    assert_eq!(gift_raise(0, 0, 40), (0, 0));
    // A quarter of what the next point needs, kept towards it.
    assert_eq!(gift_raise(0, 1, 40), (0, 10));
    assert_eq!(gift_raise(30, 1, 40), (1, 0));
    assert_eq!(gift_raise(0, 40, 40), (10, 0));
    assert_eq!(gift_raise(0, 100_000, 40).0, GIFT_CAP);
    let mut morale = Morale::new(70);
    morale.gift(gift_raise(0, 400, 40).0);
    assert_eq!(morale.value(), GIFT_CAP);
}

#[test]
fn morale_moves_courage_about_a_new_hirelings() {
    assert_eq!(courage_with(50, HIRED_MORALE), 50);
    assert_eq!(courage_with(50, 100), 70);
    assert_eq!(courage_with(50, 0), 20);
    assert_eq!(courage_with(100, 100), 100);
    assert_eq!(courage_with(10, 0), 0);
}

#[test]
fn wages_and_leaving_are_worded() {
    let lang = Lang::new(Language::English);
    let args = Args::new().text("name", "Tom").text("copper", "40");
    for key in [
        "companion-wage-paid",
        "companion-wage-missed",
        "companion-left",
    ] {
        let words = lang.render(key, &args);
        assert!(words.is_ok(), "{key}: {words:?}");
    }
}

#[test]
fn gear_taken_back_costs_half_its_worth_uncapped() {
    assert_eq!(gear_taken_fall(0, 40), 0);
    assert_eq!(gear_taken_fall(1, 40), 1);
    assert_eq!(gear_taken_fall(80, 40), gift_raise(0, 40, 40).0);
    assert_eq!(gear_taken_fall(1_000_000, 40), MORALE_MOST);
}
