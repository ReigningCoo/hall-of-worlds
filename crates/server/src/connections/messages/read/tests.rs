use super::*;

#[test]
fn debug_tools_take_more_answering_than_moves() {
    assert_eq!(effort(&ClientMessage::DevGodMode(true)), 8);
    let step = ClientMessage::Move {
        map: 1,
        number: 1,
        to: Default::default(),
    };
    assert_eq!(effort(&step), 1);
}
