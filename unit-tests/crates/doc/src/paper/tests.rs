use super::*;

const MM: f64 = 25.4;

/// And the papers of a few sizes: the code and the way, for a size upright and across.
#[test]
fn a_size_names_its_paper_upright_and_across_and_the_way_it_is_held() {
    for ((width, height), kind, way) in [
        ((14.6, 6.1), None, 2),
        ((6.1, 14.6), None, 1),
        ((6.0, 6.0), None, 1),
        ((11.71, 8.27), None, 2),
        ((7.0, 10.0), None, 1),
        ((353.0 / MM, 250.0 / MM), Some(42), 2),
        ((297.0 / MM, 210.0 / MM), Some(9), 2),
        ((210.0 / MM, 297.0 / MM), Some(9), 1),
        ((11.69, 8.27), Some(9), 2),
        ((8.5, 11.0), Some(1), 1),
        ((11.0, 8.5), Some(1), 2),
        // Ledger is Tabloid's size, and the first in the table counts.
        ((17.0, 11.0), Some(3), 2),
        // The square envelope is not a paper a page is on.
        ((220.0 / MM, 220.0 / MM), None, 1),
    ] {
        assert_eq!((kind_of_size(width, height), way_of_size(width, height)), (kind, way), "{width} by {height}");
    }
}
