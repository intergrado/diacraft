//! The places F1 tries for a row of an open menu.

use super::{menu_row_places, place_text};

fn tried(id: &str) -> Vec<String> {
    menu_row_places(id).iter().map(place_text).collect()
}

#[test]
fn a_row_of_a_menu_is_tried_as_itself_then_as_its_command_then_as_its_menu() {
    assert_eq!(tried("CanvasCopyDrawio"), ["ribbon:CanvasCopyDrawio", "cmd:clipboard.copyDrawio", "group:MenuShape"]);
    assert_eq!(tried("CanvasSwimlaneBefore"), ["ribbon:CanvasSwimlaneBefore", "cmd:window.swimlaneDo", "group:MenuLane"]);
}

#[test]
fn a_row_with_no_command_is_tried_as_itself_then_as_its_menu() {
    assert_eq!(tried("CanvasData"), ["ribbon:CanvasData", "group:MenuShape"]);
}

#[test]
fn a_control_of_a_tab_in_a_menu_is_the_tabs() {
    let places = tried("ObjectsGroup");
    assert_eq!(places.first().map(String::as_str), Some("ribbon:ObjectsGroup"), "{places:?}");
    assert!(!places.iter().any(|place| place == "group:MenuShape"), "{places:?}");
}

#[test]
fn an_id_that_is_on_no_tab_and_in_no_menu_has_no_place() {
    assert!(tried("container.plain").is_empty());
}
