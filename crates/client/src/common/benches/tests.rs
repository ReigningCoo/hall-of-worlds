use super::Benches;
use shared::id::Id;

#[test]
fn a_bench_id_reads_back_as_its_cell_and_layer() {
    for at in [
        (0, 0),
        (3, -7),
        (-1_000_000, 2_000_000),
        (8_388_607, -8_388_608),
    ] {
        for on_top in [false, true] {
            let id = Benches::id_of(at, on_top);
            assert!(id.is_stand_in());
            assert_eq!(Benches::at_of(id), Some((at, on_top)));
        }
    }
    assert_eq!(Benches::at_of(Id::stand_in(5)), None);
    assert_eq!(Benches::at_of(Id::for_test(5)), None);
    assert_eq!(Benches::at_of(Id::NOBODY), None);
}
