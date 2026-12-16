use super::*;
use crate::id::Id;
use crate::lang::{Args, Lang, Language};
use crate::protocol::CharacterId;
use crate::skill::{SkillId, Skills};

fn owner() -> CharacterId {
    CharacterId(Id::for_test(1))
}

#[test]
fn every_refusal_is_worded() {
    let lang = Lang::new(Language::English);
    for refusal in CompanionRefusal::SAMPLES {
        let args =
            (refusal.args().iter()).fold(Args::new(), |args, (key, value)| args.text(key, value));
        let words = lang.render(refusal.key(), &args);
        assert!(words.is_ok(), "{refusal:?}: {words:?}");
    }
}

#[test]
fn limits_grow_with_the_cube_root_of_the_skill() {
    let limits: Vec<u8> = [0, 1, 7, 8, 26, 27, 63, 64, 100, 125]
        .into_iter()
        .map(limit)
        .collect();
    assert_eq!(limits, [1, 1, 1, 2, 2, 3, 3, 4, 4, 5]);
}

#[test]
fn limits_come_from_animals_and_leading() {
    let mut skills = Skills::default();
    assert_eq!(
        Limits::of(&skills),
        Limits {
            pets: 1,
            hirelings: 1
        }
    );
    let find = |path| SkillId::find(path).unwrap();
    skills.set_percent(find("social/animals"), 27);
    skills.set_percent(find("social/leading"), 8);
    assert_eq!(
        Limits::of(&skills),
        Limits {
            pets: 3,
            hirelings: 2
        }
    );
}

#[test]
fn taming_and_training_are_under_animals() {
    for path in ["social/animals/taming", "social/animals/training"] {
        let id = SkillId::find(path).unwrap();
        assert_eq!(id.parent(), SkillId::find("social/animals"));
    }
}

#[test]
fn escortees_count_as_hirelings() {
    let with = WithYou::of([
        CompanionKind::Pet,
        CompanionKind::Hireling,
        CompanionKind::Escort,
    ]);
    assert_eq!(
        with,
        WithYou {
            pets: 1,
            hirelings: 2
        }
    );
    assert_eq!(with.total(), 3);
}

#[test]
fn bringing_one_keeps_to_every_limit() {
    let limits = Limits {
        pets: 2,
        hirelings: 2,
    };
    let solo = GroupSlots {
        players: 1,
        ..GroupSlots::default()
    };
    let pet = CompanionKind::Pet;
    let hireling = CompanionKind::Hireling;
    let none = WithYou::default();
    assert_eq!(may_bring(pet, none, limits, solo, 6), Ok(()));
    let two_pets = WithYou {
        pets: 2,
        hirelings: 0,
    };
    assert_eq!(
        may_bring(pet, two_pets, limits, solo, 6),
        Err(CompanionRefusal::TooManyPets { most: 2 })
    );
    assert_eq!(may_bring(hireling, two_pets, limits, solo, 6), Ok(()));
    let two_hirelings = WithYou {
        pets: 0,
        hirelings: 2,
    };
    assert_eq!(
        may_bring(CompanionKind::Escort, two_hirelings, limits, solo, 6),
        Err(CompanionRefusal::TooManyHirelings { most: 2 })
    );
    // Never more with you than the group's size.
    let wide = Limits {
        pets: 5,
        hirelings: 5,
    };
    let three = WithYou {
        pets: 2,
        hirelings: 1,
    };
    assert_eq!(
        may_bring(pet, three, wide, solo, 3),
        Err(CompanionRefusal::TooManyWithYou { most: 3 })
    );
}

#[test]
fn hirelings_take_group_slots_and_pets_do_not() {
    let limits = Limits {
        pets: 4,
        hirelings: 4,
    };
    let full = GroupSlots {
        players: 3,
        invites: 1,
        hirelings: 2,
    };
    assert_eq!(full.used(), 6);
    assert!(!full.has_room(6));
    let with = WithYou {
        pets: 0,
        hirelings: 1,
    };
    assert_eq!(
        may_bring(CompanionKind::Hireling, with, limits, full, 6),
        Err(CompanionRefusal::GroupFull { size: 6 })
    );
    assert_eq!(may_bring(CompanionKind::Pet, with, limits, full, 6), Ok(()));
}

#[test]
fn morale_gifts_stop_at_the_cap_and_deeds_reach_the_top() {
    let mut morale = Morale::default();
    assert_eq!(morale.value(), HIRED_MORALE);
    morale.gift(50);
    assert_eq!(morale.value(), GIFT_CAP);
    morale.deed();
    assert_eq!(morale.value(), MORALE_MOST);
    morale.gift(10);
    assert_eq!(morale.value(), MORALE_MOST, "a gift never lowers it");
    morale.fall(200);
    assert!(morale.is_gone());
}

#[test]
fn taking_gear_back_leaves_one_morale() {
    let mut morale = Morale::new(40);
    morale.fall_keeping_one(90);
    assert_eq!(morale.value(), 1);
    morale.fall(1);
    assert!(morale.is_gone());
    morale.fall_keeping_one(5);
    assert!(morale.is_gone(), "never raised from nothing");
}

#[test]
fn pay_shares_and_retainers() {
    let pay = Pay::new(25, 90);
    assert_eq!(pay.share, MOST_SHARE);
    assert_eq!(pay.retainer(), 13);
    assert_eq!(Pay::new(10, 20).share_of(57), 11);
}

#[test]
fn only_pets_learn_tricks_each_once() {
    let mut pet = Companion::pet(Id::for_test(2), owner(), "Brindle".into());
    assert!(pet.learn(Trick::Scout));
    assert!(pet.learn(Trick::FetchCoins));
    assert!(!pet.learn(Trick::Scout));
    assert_eq!(pet.tricks, [Trick::FetchCoins, Trick::Scout]);
    let mut hireling = Companion::hireling(Id::for_test(3), owner(), "Ana".into(), Pay::new(5, 0));
    assert!(!hireling.learn(Trick::Scout));
    assert_eq!(hireling.morale.value(), HIRED_MORALE);
    assert_eq!(
        Companion::escort(Id::for_test(4), owner(), "Tam".into()).pay,
        Pay::default()
    );
}

#[test]
fn stances_and_kinds() {
    assert_eq!(Stance::default(), Stance::Follow);
    assert!(!Stance::Stay.follows());
    assert!(Stance::Assist.follows());
    assert!(!CompanionKind::Pet.is_hireling());
    assert!(CompanionKind::Escort.is_hireling());
    for kind in CompanionKind::ALL {
        assert!(SkillId::find(kind.skill_path()).is_some());
    }
}

mod keeping {
    use crate::companion::{CompanionKind, CompanionRefusal, Keeping, WithYou, may_own};

    const ROOM: Keeping = Keeping {
        beds: 1,
        pet_beds: 1,
    };
    const FULL: Result<(), CompanionRefusal> = Err(CompanionRefusal::TooManyPets { most: 1 });

    #[test]
    fn a_bed_a_hireling_and_a_basket_a_pet() {
        let none = WithYou::default();
        assert_eq!(ROOM.may_keep(CompanionKind::Hireling, none), Ok(()));
        assert_eq!(ROOM.may_keep(CompanionKind::Pet, none), Ok(()));
        let one_each = WithYou {
            pets: 1,
            hirelings: 1,
        };
        assert_eq!(
            ROOM.may_keep(CompanionKind::Hireling, one_each),
            Err(CompanionRefusal::NoBed)
        );
        assert_eq!(
            ROOM.may_keep(CompanionKind::Pet, one_each),
            Err(CompanionRefusal::NoPetBed)
        );
        assert_eq!(
            ROOM.may_keep(CompanionKind::Escort, none),
            Err(CompanionRefusal::NotKept)
        );
    }

    #[test]
    fn owning_one_more_goes_with_you_else_to_a_bed_else_is_refused() {
        let none = WithYou::default();
        assert_eq!(may_own(CompanionKind::Pet, Ok(()), none, ROOM), Ok(true));
        assert_eq!(may_own(CompanionKind::Pet, FULL, none, ROOM), Ok(false));
        let kept = WithYou {
            pets: 1,
            hirelings: 0,
        };
        assert_eq!(
            may_own(CompanionKind::Pet, FULL, kept, ROOM),
            Err(CompanionRefusal::NoRoomForPet)
        );
        assert_eq!(
            may_own(CompanionKind::Hireling, FULL, none, Keeping::default()),
            Err(CompanionRefusal::NoRoomForHireling)
        );
        // An escortee is never kept: only why it can't come.
        assert_eq!(
            may_own(CompanionKind::Escort, FULL, none, ROOM),
            Err(FULL.unwrap_err())
        );
    }
}
