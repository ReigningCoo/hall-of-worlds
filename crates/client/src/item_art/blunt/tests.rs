use shared::blunt::{Family, commission_blunt, roll_blunt, weapon_names};
use shared::creature::Size;
use shared::item::Quality;
use shared::item_form::Limits;
use shared::rng::Seed;

use super::super::ranged::fit::{fitted, inside};
use super::super::ranged::model::Triangle;
use super::*;

/// Every name of every family, a few of each, and plenty rolled at random.
fn weapons() -> Vec<BluntForm> {
    let mut forms = Vec::new();
    for family in Family::ALL {
        for name in weapon_names(family) {
            for number in 0..4 {
                let mut rng = Seed::new(number).derive(name).rng();
                let limits = Limits::default();
                let made = commission_blunt(&mut rng, name, Quality::Common, Size::Medium, &limits);
                forms.extend(made.map(|rolled| rolled.form));
            }
        }
        for number in 0..40 {
            let mut rng = Seed::new(number).derive("blunt art").rng();
            forms.push(roll_blunt(&mut rng, family, Quality::Rare));
        }
    }
    forms
}

fn finite(triangles: &[(Stuff, Vec<Triangle>)]) -> bool {
    let corners = triangles
        .iter()
        .flat_map(|(_, triangles)| triangles.iter().flatten());
    corners.clone().count() > 0 && corners.into_iter().all(|corner| corner.is_finite())
}

#[test]
fn every_blunt_weapon_stays_inside_its_picture_with_room_for_its_edge() {
    let forms = weapons();
    assert!(forms.len() > 400, "{}", forms.len());
    for form in forms {
        let shape = form.shape();
        let look = BluntLook::new(&form, (shape.width, shape.height));
        let (model, fit) = build(&look.form);
        let placed = fitted(&model, look.cells, fit);
        assert!(finite(&placed), "{}: {form:?}", form.name());
        assert!(inside(&placed, look.cells), "{}: {form:?}", form.name());
    }
}

#[test]
fn a_hidden_part_never_shows_in_a_look() {
    let forms = weapons();
    let hidden = forms
        .iter()
        .find(|form| form.hidden != shared::blunt::Hidden::None)
        .expect("something hides a part");
    let look = BluntLook::new(hidden, (1, 1));
    assert_eq!(look.form.hidden, shared::blunt::Hidden::None);
    let mut plain = *hidden;
    plain.hidden = shared::blunt::Hidden::None;
    assert_eq!(look, BluntLook::new(&plain, (1, 1)));
}
