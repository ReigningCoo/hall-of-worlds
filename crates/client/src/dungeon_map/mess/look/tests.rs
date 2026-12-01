use shared::inn::{MessKind, MessMark};

use super::mess_shell;

#[test]
fn every_look_makes_a_flat_mark_within_its_cell() {
    for kind in [MessKind::Crumbs, MessKind::Spill] {
        for look in (0..=u16::MAX).step_by(97) {
            let shell = mess_shell(&MessMark {
                at: (0, 0),
                kind,
                look,
            });
            assert!(!shell.is_empty());
            for point in &shell.positions {
                assert!(point.y.abs() < 0.01, "{kind:?} {look}: {point}");
                assert!(point.x.abs() < 0.6 && point.z.abs() < 0.6, "{point}");
            }
        }
    }
}
