//! The quick check: whether the cells round a piece still join each other close
//! by. If they do, any route that crossed the piece can go round it instead, so
//! nothing is cut off and the whole level needn't be filled again.

use super::Reach;

/// The cells from a piece's north-west to its south-east and one further out
/// each way, kept on the grid; as columns and rows.
struct Around {
    cols: (i64, i64),
    rows: (i64, i64),
}

impl Around {
    fn contains(&self, (col, row): (i64, i64)) -> bool {
        (self.cols.0..=self.cols.1).contains(&col) && (self.rows.0..=self.rows.1).contains(&row)
    }
}

fn beside((col, row): (i64, i64)) -> [(i64, i64); 4] {
    [
        (col + 1, row),
        (col - 1, row),
        (col, row + 1),
        (col, row - 1),
    ]
}

impl Reach {
    /// Whether all the cells of `reached` beside the `taken` ones (which count
    /// as wall already) join each other within one cell of them. `false` only
    /// means a fill has to tell.
    pub(super) fn joined_round(&self, reached: &[bool], taken: &[usize]) -> bool {
        let taken: Vec<_> = taken.iter().map(|&i| self.col_and_row(i)).collect();
        let Some(around) = self.around(&taken) else {
            return false;
        };
        let is_open = |cell: (i64, i64)| {
            let i = || (cell.1 * self.width + cell.0) as usize;
            around.contains(cell) && self.open[i()] && reached[i()]
        };
        let mut to_join: Vec<_> = (taken.iter().copied().flat_map(beside))
            .filter(|&cell| is_open(cell))
            .collect();
        let Some(&first) = to_join.first() else {
            return false;
        };
        let mut joined = vec![first];
        let mut next = 0;
        while let Some(&cell) = joined.get(next) {
            next += 1;
            for cell in beside(cell) {
                if is_open(cell) && !joined.contains(&cell) {
                    joined.push(cell);
                }
            }
        }
        to_join.retain(|cell| !joined.contains(cell));
        to_join.is_empty()
    }

    fn col_and_row(&self, i: usize) -> (i64, i64) {
        (i as i64 % self.width, i as i64 / self.width)
    }

    fn around(&self, taken: &[(i64, i64)]) -> Option<Around> {
        let cols = || taken.iter().map(|cell| cell.0);
        let rows = || taken.iter().map(|cell| cell.1);
        Some(Around {
            cols: (
                (cols().min()? - 1).max(0),
                (cols().max()? + 1).min(self.width - 1),
            ),
            rows: (
                (rows().min()? - 1).max(0),
                (rows().max()? + 1).min(self.height - 1),
            ),
        })
    }
}
