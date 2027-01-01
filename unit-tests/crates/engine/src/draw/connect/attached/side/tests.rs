use super::*;

#[test]
fn the_word_and_the_edge_of_a_side_name_it() {
    for (edge, side) in Side::ALL.into_iter().enumerate() {
        assert_eq!((side.edge(), Side::of_edge(edge)), (edge, Some(side)));
    }
    assert_eq!(Side::of_edge(4), None);
    assert_eq!(Side::ALL.map(Side::word), ["left", "right", "top", "bottom"]);
}
