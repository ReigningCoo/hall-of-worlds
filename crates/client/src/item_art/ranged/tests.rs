use shared::creature::Size;
use shared::item::ItemKind;
use shared::ranged::{Ammo, AmmoForm, AmmoMake, designs, roll_design};
use shared::rng::Seed;

use super::fit::inside;
use super::*;

fn weapons() -> impl Iterator<Item = RangedLook> {
    designs().flat_map(|design| {
        [Size::Tiny, Size::Medium, Size::Giant]
            .into_iter()
            .flat_map(move |size| {
                (0..20).filter_map(move |number| {
                    let mut rng = Seed::new(number).derive("ranged art").rng();
                    let form = roll_design(&mut rng, design, size, None)?;
                    let shape = form.shape();
                    Some(RangedLook {
                        form,
                        cells: (shape.width, shape.height),
                    })
                })
            })
    })
}

fn finite(triangles: &[(Stuff, Vec<Triangle>)]) -> bool {
    let corners = triangles
        .iter()
        .flat_map(|(_, triangles)| triangles.iter().flatten());
    corners.clone().count() > 0 && corners.into_iter().all(|corner| corner.is_finite())
}

#[test]
fn every_ranged_weapon_stays_inside_its_picture_with_room_for_its_edge() {
    for look in weapons() {
        let (model, fit) = build(&look);
        let placed = fitted(&model, look.cells, fit);
        assert!(finite(&placed), "{:?}", look.form);
        assert!(inside(&placed, look.cells), "{:?}", look.form);
    }
}

#[test]
fn every_piece_of_ammunition_stays_inside_its_picture() {
    for ammo in Ammo::ALL {
        for make in AmmoMake::every(ammo) {
            let form = AmmoForm { make, shaft: None };
            let shape = form.shape();
            let cells = (shape.width, shape.height);
            let model = ammo::ammo(make);
            for fit in [Fit::Long, Fit::Even] {
                let placed = fitted(&model, cells, fit);
                assert!(finite(&placed), "{make:?}");
                assert!(inside(&placed, cells), "{make:?}");
            }
        }
    }
}

#[test]
fn every_holder_and_spanning_tool_stays_inside_its_picture() {
    let kinds = ItemKind::ALL.into_iter().filter(|&kind| is_gear(kind));
    let kinds: Vec<ItemKind> = kinds.collect();
    assert_eq!(kinds.len(), 7);
    for kind in kinds {
        let cells = gear_cells(kind);
        let placed = fitted(&gear::gear(kind), cells, Fit::Even);
        assert!(finite(&placed), "{kind:?}");
        assert!(inside(&placed, cells), "{kind:?}");
    }
}
