//! A body that stays partway between two others, as a castrate's or a
//! juvenile's does. A shapeshift's blend shrinks horns or a coat of another
//! kind to nothing by halfway, where the new kind starts to grow: right for
//! something passing through, but a body that stops there would have none.

use super::super::Layout;
use super::super::blend::{HALF, mix};
use super::super::parts::Horns;

/// `t` thousandths of the way from `a` to `b`, to stay so: the nearer one's
/// kind of horns and coat (`b`'s at exactly halfway), at the length between
/// the two.
pub(super) fn between(a: &Layout, b: &Layout, t: i32) -> Layout {
    let mut body = Layout::blend(a, b, t);
    let (from, to) = (&a.parts, &b.parts);
    let nearer = if t >= HALF { to } else { from };
    body.parts.horns = nearer.horns;
    body.parts.horn_length = match nearer.horns {
        Horns::None => 0,
        _ => mix(from.horn_length, to.horn_length, t),
    };
    body.parts.coat_shape = nearer.coat_shape;
    body.parts.coat_length = mix(from.coat_length, to.coat_length, t);
    body
}
