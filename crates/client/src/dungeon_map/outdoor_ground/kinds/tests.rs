use super::*;

/// The shader tells that the layers are loaded by the first kind's repeat
/// being more than 0, and rows that must line up by theirs being less.
#[test]
fn only_furrows_line_up() {
    assert!(GroundKind::ALL[0].repeat() > 0.0);
    for kind in GroundKind::ALL {
        let lines_up = kind.repeat() < 0.0;
        assert_eq!(lines_up, kind == GroundKind::Furrows, "{kind:?}");
        assert!(kind.repeat().abs() >= CELL_SIZE, "{kind:?}");
    }
}
