//! The cells a walk passes through on its way.

use crate::spot::Spot;

/// How much of a cell a walk must go through to count as going into it, in
/// units: less is only brushing its corner.
const BRUSHED: usize = 8;

/// A spot in each cell that a straight walk from `from` to `to` goes through
/// between the one it starts in and the one it ends in, in order: half way
/// through its part of the walk. For what waits in a cell for whoever comes
/// into it (traps). Only for moves of a legal length: it looks at every unit.
pub fn cells_passed(from: Spot, to: Spot) -> Vec<Spot> {
    let length = i64::try_from(from.distance(to)).unwrap_or(i64::MAX);
    let mut passed = Vec::new();
    let mut run: Vec<Spot> = Vec::new();
    for at in (1..=length).map(|gone| from.towards(to, gone, length)) {
        if run.first().is_some_and(|first| first.cell() != at.cell()) {
            if run.len() >= BRUSHED {
                passed.push(run[run.len() / 2]);
            }
            run.clear();
        }
        if at.cell() == to.cell() {
            break;
        }
        if at.cell() != from.cell() {
            run.push(at);
        }
    }
    passed
}
