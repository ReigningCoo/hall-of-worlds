use super::PartMove;
use crate::id::Id;
use crate::protocol::{BenchAsk, ClientMessage};

/// The largest message the server reads (`network`'s `MAX_MESSAGE`).
const LARGEST: usize = 64 * 1024;

#[test]
fn a_part_named_again_is_about_the_new_id() {
    let (stand_in, id) = (Id::stand_in(1), Id::for_test(7));
    let drop = ClientMessage::DropItem { item: stand_in };
    let part = PartMove::of(&drop).expect("can be done with a part");
    assert_eq!(part.message(), drop);
    let named = part.naming(id).message();
    assert_eq!(named, ClientMessage::DropItem { item: id });
    assert_eq!(PartMove::of(&ClientMessage::UseExit), None);
    let put = |item| {
        ClientMessage::Bench(BenchAsk::Put {
            bench: (3, -4),
            on_top: false,
            item,
        })
    };
    let part = PartMove::of(&put(stand_in)).expect("a part goes on a bench too");
    assert_eq!(part.message(), put(stand_in));
    assert_eq!(part.naming(id).message(), put(id));
}

/// A part message never holds another: the largest message made of them is
/// refused at the first, on a small stack.
#[test]
fn a_part_message_holds_no_other_message() {
    let one = ClientMessage::FromStack {
        stack: Id::for_test(7),
        items: Vec::new(),
        then: PartMove::DropItem {
            item: Id::for_test(8),
        },
    };
    let whole = postcard::to_allocvec(&one).expect("messages always encode");
    let then = postcard::to_allocvec(&PartMove::DropItem {
        item: Id::for_test(8),
    });
    let head = &whole[..whole.len() - then.expect("encodes").len()];
    let bytes: Vec<u8> = head.iter().copied().cycle().take(LARGEST).collect();
    let refused = std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(move || postcard::from_bytes::<ClientMessage>(&bytes).is_err())
        .expect("a thread")
        .join();
    assert_eq!(refused.ok(), Some(true));
}
