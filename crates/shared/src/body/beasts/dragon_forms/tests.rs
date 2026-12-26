use super::*;
use crate::body::Role;

const DRAGON: CreatureKind = CreatureKind::Dragon;

fn grown(form: DragonForm) -> Layout {
    let look = Appearance::default().in_form(DRAGON, form);
    Layout::of_look(DRAGON, Gender::Neutral, Stage::Adult, &look).unwrap()
}

/// From the tip of its nose to its tail's, in millimetres, as far as they lie apart.
fn long(layout: &Layout) -> i32 {
    layout.chin()[2] + layout.head.length - layout.spine.base[2] + layout.parts.tail
}

#[test]
fn every_form_has_four_legs_and_its_own_wings() {
    for (form, pairs) in [
        (DragonForm::Winged, 1),
        (DragonForm::FourWinged, 2),
        (DragonForm::Wingless, 0),
    ] {
        let body = grown(form);
        let legs = |role: Role| body.limbs().filter(|limb| limb.role == role).count();
        assert_eq!((legs(Role::Foreleg), legs(Role::Hindleg)), (2, 2));
        assert_eq!(body.parts.wings.beside(), pairs, "{form:?}");
        assert_eq!(body.parts.wing > 0, pairs > 0, "{form:?}");
        assert_eq!(body.parts.winds, pairs == 0, "{form:?}");
        assert!((5000..=7500).contains(&long(&body)), "{}", long(&body));
    }
}

#[test]
fn a_wingless_one_is_longer_and_thinner() {
    let (heavy, thin) = (grown(DragonForm::Winged), grown(DragonForm::Wingless));
    assert!(long(&thin) > long(&heavy));
    assert!(thin.spine.chest.half.0 * 3 < heavy.spine.chest.half.0 * 2);
}

#[test]
fn the_usual_body_is_the_first_form() {
    let usual = Layout::of(DRAGON).unwrap();
    assert_eq!(usual, grown(DragonForm::ALL[0]));
    assert_eq!(
        Some(usual),
        Layout::in_form(DRAGON, Some(DragonForm::ALL[0]))
    );
}

#[test]
fn hatchlings_have_their_form_too() {
    for form in DragonForm::ALL {
        let look = Appearance::default().in_form(DRAGON, form);
        let young = Layout::of_look(DRAGON, Gender::Female, Stage::Young, &look).unwrap();
        assert_eq!(young.parts.wings, grown(form).parts.wings);
        assert!(long(&young) * 2 < long(&grown(form)));
    }
}
