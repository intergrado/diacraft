//! A `SETF` of a cell that recalculation works out is found wherever it stands, and one of a menu or an event is not.

use diacraft_doc::RowKey;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::sets_on_recalculation;

fn of(shape: ShapeBuilder) -> bool {
    sets_on_recalculation(&DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build())
}

#[test]
fn a_setf_of_a_menu_or_an_event_is_not_one_of_a_recalculation() {
    let item = ShapeBuilder::new(1).row_formula("Actions", None, RowKey::name("Go"), "Action", "SETF(GETREF(Width),1)", "0");
    let event = ShapeBuilder::new(1).formula("EventDblClick", "SETF(GETREF(Width),1)", "0");
    assert!(!of(item) && !of(event) && !of(ShapeBuilder::new(1).formula("Width", "Height*2", "2")));
}

#[test]
fn a_setf_of_a_cell_a_recalculation_works_out_is_found_in_a_shape_a_member_and_a_master() {
    let call = |id: u32| ShapeBuilder::new(id).row_formula("User", None, RowKey::name("Go"), "Value", "IF(TRUE,_SetF(GETREF(Width),1),0)", "0");
    assert!(of(call(1)));
    assert!(of(ShapeBuilder::new(1).child(call(2))));
    let master = MasterBuilder::new().shape(call(5));
    assert!(sets_on_recalculation(&DocBuilder::new().master(1, master).page(1, PageBuilder::new()).build()));
}
