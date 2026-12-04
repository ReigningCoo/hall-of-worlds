//! A process's steps by row (jewellery plan PR 2): each row's own before the
//! join, then the join and every step after it (working the joined piece,
//! in the top row).

use super::{JewelRefused, JewelStep, Row, Tool};

/// The tools of each part, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rows {
    pub top: Vec<Tool>,
    pub bottom: Vec<Tool>,
    /// The join first, if any, then what follows it.
    pub after: Vec<Tool>,
}

/// Splits `steps`: refused for a bottom step or a second join after the
/// first.
pub fn split(steps: &[JewelStep]) -> Result<Rows, JewelRefused> {
    let mut rows = Rows::default();
    let mut joined = false;
    for step in steps {
        match (joined, step.row) {
            (false, Row::Top) => rows.top.push(step.tool),
            (false, Row::Bottom) => rows.bottom.push(step.tool),
            (false, Row::Join) => {
                joined = true;
                rows.after.push(step.tool);
            }
            (true, Row::Top) => rows.after.push(step.tool),
            (true, _) => return Err(JewelRefused::Rows),
        }
    }
    Ok(rows)
}
