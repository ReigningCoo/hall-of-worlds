use super::*;

/// The spots within a few cells, wherever in their cells they are: the same
/// as looking at every one.
#[test]
fn only_what_is_in_the_cells_is_found() {
    let spots = (-900..=900)
        .step_by(60)
        .flat_map(|x| (-900..=900).step_by(60).map(move |y| Spot::new(x, y)));
    let map: SpotMap<()> = spots.map(|at| (at, ())).collect();
    for cells in [(-2, -1, 3, 2), (0, 0, 1, 1), (-9, -9, 20, 20), (1, 1, 0, 4)] {
        let (min_x, min_y, width, height) = cells;
        let inside = |at: &Spot| {
            let (x, y) = at.cell();
            (min_x..min_x + width).contains(&x) && (min_y..min_y + height).contains(&y)
        };
        let found: Vec<Spot> = map.within(cells).map(|(&at, _)| at).collect();
        let all: Vec<Spot> = map.keys().copied().filter(inside).collect();
        assert_eq!(found, all, "{cells:?}");
    }
}
