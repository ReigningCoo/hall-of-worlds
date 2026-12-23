use shared::companion::{CompanionKind, CompanionLook};
use shared::id::Id;

use super::words;
use crate::common::{Companioned, HoverName};

#[test]
fn others_are_named_only_when_pointed_at_or_targeted() {
    let wolf = HoverName("wolf".into());
    assert_eq!(words(None, Some(&wolf), false), None);
    assert_eq!(words(None, Some(&wolf), true).as_deref(), Some("wolf"));
}

#[test]
fn companions_are_always_named_by_their_own_name() {
    let brindle = Companioned {
        name: "Brindle".into(),
        companion: CompanionLook {
            owner: Id::for_test(1),
            owner_name: "Ana".into(),
            kind: CompanionKind::Pet,
            out: false,
        },
    };
    let hover = HoverName("Brindle, Ana's dog".into());
    for chosen in [false, true] {
        let shown = words(Some(&brindle), Some(&hover), chosen);
        assert_eq!(shown.as_deref(), Some("Brindle"));
    }
}
