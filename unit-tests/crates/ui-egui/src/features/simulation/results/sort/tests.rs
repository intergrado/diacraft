use diacraft_engine::simulation::Column;

use super::*;

#[test]
fn a_heading_sorts_up_then_down_then_gives_the_order_of_the_process() {
    let up = Sort::pressed(None, Column::Quantity);
    assert_eq!(up, Some(Sort { column: Column::Quantity, is_descending: false }));
    let down = Sort::pressed(up, Column::Quantity);
    assert_eq!(down, Some(Sort { column: Column::Quantity, is_descending: true }));
    assert_eq!(Sort::pressed(down, Column::Quantity), None);
}

#[test]
fn another_heading_starts_up() {
    let down = Some(Sort { column: Column::Quantity, is_descending: true });
    assert_eq!(Sort::pressed(down, Column::Uses), Some(Sort { column: Column::Uses, is_descending: false }));
}
