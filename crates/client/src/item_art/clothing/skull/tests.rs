use super::*;

#[test]
fn an_opening_has_rows_close_to_its_ends_so_it_is_round_there() {
    let gap = |down: f32| match (0.31..0.83).contains(&down) {
        true => 1.0,
        false => 0.0,
    };
    let rows = rows_down((0.0, 1.0), &gap);
    assert!(rows.windows(2).all(|pair| pair[0] <= pair[1]), "{rows:?}");
    for end in [0.31, 0.83] {
        let near = rows
            .iter()
            .filter(|&&down| (down - end).abs() < 0.03)
            .count();
        assert!(near >= 3, "{end}: {rows:?}");
    }
    assert_eq!(rows.last(), Some(&1.0));
}

#[test]
fn cloth_with_no_opening_has_even_rows() {
    let rows = rows_down((0.0, 1.0), &|_| 0.0);
    assert_eq!(rows.len(), 17);
}
