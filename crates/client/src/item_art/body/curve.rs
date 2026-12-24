//! Smooth curves through rows of numbers: a body's outline told by a few sizes along it.

/// The numbers this far along rows that each begin with how far along they are: a smooth
/// curve through them, never past them, and the end rows' beyond either end.
pub(super) fn through_rows<const N: usize>(rows: &[[f32; N]], along: f32) -> [f32; N] {
    let last = rows.len() - 1;
    let next = (rows.iter())
        .position(|row| row[0] > along)
        .unwrap_or(last)
        .max(1);
    let (a, b) = (rows[next - 1], rows[next]);
    let long = b[0] - a[0];
    let t = ((along - a[0]) / long).clamp(0.0, 1.0);
    std::array::from_fn(|of| {
        if of == 0 {
            return along;
        }
        let slope = |row: usize| {
            let to = |row: usize| {
                (rows[row + 1][of] - rows[row][of]) / (rows[row + 1][0] - rows[row][0])
            };
            match row {
                0 => to(0),
                _ if row == last => to(row - 1),
                // Level where it turns, else gentler than either side (their harmonic
                // mean).
                _ => match (to(row - 1), to(row)) {
                    (p, q) if p * q <= 0.0 => 0.0,
                    (p, q) => 2.0 * p * q / (p + q),
                },
            }
        };
        let (p, q) = (slope(next - 1) * long, slope(next) * long);
        let (t2, t3) = (t * t, t * t * t);
        a[of] * (2.0 * t3 - 3.0 * t2 + 1.0)
            + p * (t3 - 2.0 * t2 + t)
            + b[of] * (3.0 * t2 - 2.0 * t3)
            + q * (t3 - t2)
    })
}
