use super::*;

#[test]
fn ways_say_where_they_go() {
    assert_eq!(go_label(FabPart::Stairs { up: true }), "Go up");
    assert_eq!(go_label(FabPart::Stairs { up: false }), "Go down");
    assert_eq!(go_label(FabPart::Gate), "Go through");
    assert_eq!(go_label(FabPart::InnWay((1, 2))), "Go through");
}
