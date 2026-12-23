use super::*;

fn coo(gender: Gender) -> Layout {
    Layout::of_gender(CreatureKind::Coo, gender).unwrap()
}

#[test]
fn coo_bulls_are_bigger_with_forward_horns_and_cows_upturned() {
    let (bull, cow, neutral) = (coo(Gender::Male), coo(Gender::Female), coo(Gender::Neutral));
    assert_eq!(neutral, Layout::of(CreatureKind::Coo).unwrap());
    assert_eq!(bull.parts.horns, Horns::Forward);
    assert_eq!(cow.parts.horns, Horns::Upturned);
    assert_eq!(neutral.parts.horns, Horns::Upturned);
    // About 125 cm and 105 cm high, by the hips' height.
    let hips = |layout: &Layout| layout.spine.base[1];
    assert!(hips(&bull) > hips(&neutral) && hips(&neutral) > hips(&cow));
    let ratio = hips(&bull) * 100 / hips(&cow);
    assert!((115..=122).contains(&ratio), "{ratio}");
    // Cows' horns a little longer, even though they are smaller.
    assert!(cow.parts.horn_length > bull.parts.horn_length);
    assert_eq!(bull.parts.udder, 0);
    assert!(neutral.parts.fringe > 0 && neutral.parts.tail_hair > 0);
}

#[test]
fn only_kinds_with_sexes_change_by_gender() {
    for kind in CreatureKind::ALL {
        if Beast::of(kind).is_some_and(|beast| beast.sexes.is_some()) {
            continue;
        }
        for gender in [Gender::Male, Gender::Female] {
            let mut sexed = Layout::of_gender(kind, gender);
            // Peoples are only told which sex to draw: no figure differs.
            if let Some(layout) = sexed.as_mut().filter(|body| body.worn_frame().is_some()) {
                assert_eq!(layout.parts.sex, gender, "{kind:?}");
                layout.parts.sex = Gender::Neutral;
            }
            assert_eq!(sexed, Layout::of(kind), "{kind:?}");
        }
    }
}

#[test]
fn a_sex_puts_all_its_parts_on_and_keeps_the_rest() {
    let neutral = Beast::of(CreatureKind::Coo).unwrap().parts;
    // A sex made from the body itself changes nothing.
    assert_eq!(Sex::of(neutral).on(neutral), neutral);
    let stag = Sex {
        antlers: 900,
        tines: 5,
        tusks: 60,
        beard: 120,
        comb: 30,
        wattles: 25,
        snood: 40,
        caruncles: 6,
        knob: 12,
        spurs: 20,
        tail: None,
        hump: 300,
        udder: 0,
        horns: crate::body::Horns::None,
        horn_length: 0,
        mane: 40,
        dewlap: -500,
        neck: 0,
        size: WHOLE,
    };
    let parts = stag.on(neutral);
    // The mane and dewlap are added to the body's, never below none.
    assert_eq!(parts.mane, neutral.mane + 40);
    assert_eq!(parts.dewlap, 0);
    assert_eq!((parts.antlers, parts.tines, parts.tusks), (900, 5, 60));
    assert_eq!((parts.beard, parts.comb, parts.wattles), (120, 30, 25));
    assert_eq!((parts.hump, parts.udder), (300, 0));
    assert_eq!(parts.horns, crate::body::Horns::None);
    assert_eq!(parts.fringe, neutral.fringe);
    assert_eq!(parts.tail_hair, neutral.tail_hair);
    assert_eq!((parts.snood, parts.caruncles), (40, 6));
    assert_eq!((parts.knob, parts.spurs), (12, 20));
    // No tail of its own keeps the body's; one of its own replaces it.
    assert_eq!(
        (parts.tail, parts.tail_shape),
        (neutral.tail, neutral.tail_shape)
    );
    let sickled = Sex {
        tail: Some((crate::body::Tail::Sickle, 250)),
        ..stag
    };
    let parts = sickled.on(neutral);
    assert_eq!(
        (parts.tail_shape, parts.tail),
        (crate::body::Tail::Sickle, 250)
    );
}
