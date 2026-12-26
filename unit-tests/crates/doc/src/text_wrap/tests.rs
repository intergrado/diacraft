use super::*;

#[test]
fn one_keeps_the_words_whole_and_nothing_else_does() {
    assert!(keeps_words_whole(Some(1.0)));
    for other in [None, Some(0.0), Some(2.0), Some(-1.0), Some(0.999_999), Some(f64::NAN), Some(f64::INFINITY)] {
        assert!(!keeps_words_whole(other), "{other:?}");
    }
}

#[test]
fn the_cell_is_the_value_of_the_row_by_its_name() {
    assert_eq!(cell(), &CellAddr::in_row("User", None, RowKey::name("DiaCraftWrap"), "Value"));
}
