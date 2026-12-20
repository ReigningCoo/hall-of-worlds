//! The ground's corner heights as rows of numbers.

use super::AreaError;
use crate::relief::Relief;

/// `relief`'s corners, a row of numbers from the north, spaces between.
pub(super) fn heights_text(relief: &Relief) -> Vec<String> {
    let (min_x, min_y, width, height) = relief.bounds();
    (min_y..=min_y + height)
        .map(|y| {
            (min_x..=min_x + width)
                .map(|x| relief.corner(x, y).to_string())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

/// The heights written in `rows` over `bounds`: `height + 1` rows of
/// `width + 1` whole numbers. Faults name level `index`.
pub(super) fn relief_of(
    index: usize,
    bounds: (i64, i64, i64, i64),
    rows: &[String],
) -> Result<Relief, AreaError> {
    let (_, _, width, height) = bounds;
    let wanted = (height + 1) as usize;
    if rows.len() != wanted {
        let what = format!("{} rows of heights, not {wanted}", rows.len());
        return Err(AreaError::level(index, what));
    }
    let mut corners = Vec::with_capacity(rows.len());
    for (row, text) in rows.iter().enumerate() {
        let numbers: Vec<&str> = text.split_whitespace().collect();
        if numbers.len() != (width + 1) as usize {
            let what = format!("{} heights, not {}", numbers.len(), width + 1);
            return Err(AreaError::at(index, row + 1, 1, what));
        }
        let mut line = Vec::with_capacity(numbers.len());
        for (column, number) in numbers.iter().enumerate() {
            let Ok(height) = number.parse::<i32>() else {
                let what = format!("height \"{number}\" isn't a whole number");
                return Err(AreaError::at(index, row + 1, column + 1, what));
            };
            line.push(height);
        }
        corners.push(line);
    }
    let (min_x, min_y, _, _) = bounds;
    Ok(Relief::from_fn(bounds, |x, y| {
        corners[(y - min_y) as usize][(x - min_x) as usize]
    }))
}
