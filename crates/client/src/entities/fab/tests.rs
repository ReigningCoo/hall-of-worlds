use shared::companion::{CompanionKind, CompanionLook};
use shared::id::Id;

use super::add_categories;
use crate::common::{Companioned, FabCategories, FabCategory, Other, led_group};

fn mob() -> Other {
    let kind = shared::creature::CreatureKind::Wolf;
    Other {
        id: Id::for_test(9),
        kind,
        feeling: shared::sheet::Feeling::None,
        player: false,
        never_trades: false,
        size: kind.def().size,
    }
}

fn whose(owner: u128) -> Companioned {
    Companioned {
        name: "Rex".into(),
        companion: CompanionLook {
            owner: Id::for_test(owner),
            owner_name: "Ann".into(),
            kind: CompanionKind::Pet,
            out: false,
        },
    }
}

fn categories(companion: Option<&Companioned>) -> FabCategories {
    let mut found = FabCategories::default();
    add_categories(&mut found, &mob(), companion, &led_group());
    found
}

#[test]
fn own_and_mates_companions_are_not_fought() {
    let own = categories(Some(&whose(1)));
    assert!(own.has(FabCategory::OwnCompanion) && !own.has(FabCategory::Hostile));
    let mates = categories(Some(&whose(2)));
    assert!(!mates.has(FabCategory::OwnCompanion) && !mates.has(FabCategory::Hostile));
    assert!(categories(Some(&whose(7))).has(FabCategory::Hostile));
    assert!(categories(None).has(FabCategory::Hostile));
}
