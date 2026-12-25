//! A chain's later stories keep to what its earlier quests did.

use crate::story::plot_tests::request;
use crate::story::*;

const ROLES: [Role; 3] = [Role::Giver, Role::Relative, Role::Rival];

/// Beats that tell of the relative as dead or gone for good.
const LOST: [Beat; 5] = [
    Beat::DiedThere,
    Beat::DyingWish,
    Beat::Murdered,
    Beat::Eloped,
    Beat::LeftOnPurpose,
];

/// The next quest of a chain after `first`, asking `goal`.
fn next(seed: u64, first: &Story, goal: Goal) -> Request {
    let mut later = request(seed, goal);
    later.text_seed = later.text_seed.derive("step 2");
    later.reason = Some(first.reason);
    later.later_step = true;
    later.carried = first.carry_finished(&ROLES, true);
    later
}

#[test]
fn whoever_was_brought_home_is_home_in_the_next_story() {
    let (mut people, mut pets) = (0, 0);
    for seed in 0..200 {
        let first = tell(&request(seed, Goal::Escort)).story;
        for &goal in Goal::ALL {
            let later = next(seed, &first, goal);
            let beats: Vec<Beat> = tell(&later).story.beats().collect();
            if first.beats().any(|beat| beat == Beat::Bring) {
                people += 1;
                let relative = later.carried.member(Role::Relative).unwrap();
                assert_eq!(relative.state, State::Alive);
                assert_eq!(later.carried.errand, None);
                assert!(!beats.contains(&Beat::LeftOnPurpose), "{beats:?}");
                if goal != Goal::Escort {
                    assert!(!beats.contains(&Beat::RelativeWent), "{beats:?}");
                    assert!(!beats.contains(&Beat::DiedThere), "{beats:?}");
                }
            }
            if first.beats().any(|beat| beat == Beat::BringPet) {
                pets += 1;
                assert_eq!(later.carried.pet.as_ref().unwrap().state, State::Alive);
                if goal != Goal::Escort {
                    assert!(!beats.contains(&Beat::PetStrayed), "{beats:?}");
                }
            }
        }
    }
    assert!(people > 0 && pets > 0, "{people} people, {pets} pets");
}

#[test]
fn a_slain_boss_leads_no_one_in_the_next_story() {
    let mut named = 0;
    for seed in (0..400).step_by(2) {
        let first = tell(&request(seed, Goal::Slay)).story;
        named += u32::from(first.cast.boss.is_some());
        let later = next(seed, &first, Goal::Find);
        assert_eq!(later.carried.boss, None);
        assert_eq!(tell(&later).story.cast.boss, None);
    }
    assert!(named > 0);
}

#[test]
fn someone_walked_home_is_never_told_of_as_dead_or_gone() {
    let mut others = 0;
    for seed in 0..400 {
        for dark in [false, true] {
            let mut escort = request(seed, Goal::Escort);
            escort.dark = dark;
            let beats: Vec<Beat> = tell(&escort).story.beats().collect();
            assert!(!beats.iter().any(|beat| LOST.contains(beat)), "{beats:?}");
        }
        // After a story that did tell of them so, it is someone else.
        let first = tell(&request(seed, Goal::Find)).story;
        let Some(lost) = (first.cast.member(Role::Relative))
            .filter(|relative| matches!(relative.state, State::Dead | State::Gone))
        else {
            continue;
        };
        let story = tell(&next(seed, &first, Goal::Escort)).story;
        if let Some(relative) = story.cast.member(Role::Relative) {
            others += 1;
            assert_ne!(relative.person, lost.person);
            assert!(!matches!(relative.state, State::Dead | State::Gone));
        }
    }
    assert!(others > 0);
}

#[test]
fn a_remedy_to_deliver_is_not_one_the_giver_still_needs() {
    for seed in 0..600 {
        let mut request = request(seed, Goal::Deliver);
        request.item = Some(ItemCategory::Remedy);
        let beats: Vec<Beat> = tell(&request).story.beats().collect();
        assert!(!beats.contains(&Beat::SickAtHome), "{beats:?}");
    }
}
