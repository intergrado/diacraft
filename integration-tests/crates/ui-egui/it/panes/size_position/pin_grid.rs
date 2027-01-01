//! The Pin Pos grid of Size & Position with several shapes selected.

use serde_json::json;

use crate::edit::guides::guides::page_id;
use crate::edit::text::editing::{drag_tile_to, edit_window, shape_ids};
use crate::panes::panes::{click_on, open};
use crate::support::Window;

/// The grid marks the place of the primary shape's pin, and a press on it gives the place to the others. Catches a press that asks the primary shape alone.
#[test]
fn a_press_on_the_place_of_the_primary_shapes_pin_moves_the_pins_of_the_others() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 3.0, 6.0);
    drag_tile_to(&mut w, "Diamond", 7.0, 3.0);
    let (ids, page) = (shape_ids(&w), page_id(&w));
    w.state_mut().execute("shape.pin", &json!({"ids": [ids[1]], "at": "top-left", "page": page})).unwrap();
    w.state_mut().select(&ids);
    open(&mut w, "size_position");
    let pins = |w: &mut Window| {
        let answer = w.state_mut().execute("shape.placement", &json!({"ids": ids, "page": page})).unwrap();
        [0, 1].map(|at: usize| answer["shapes"][at]["pin_at"].clone())
    };
    assert_eq!(pins(&mut w), [json!("center"), json!("top-left")], "the fixture");
    click_on(&mut w, "pane.size.pin.center");
    assert_eq!(pins(&mut w), [json!("center"), json!("center")]);
    // With every pin there, a press sends nothing.
    let rev = w.state().session().revision();
    click_on(&mut w, "pane.size.pin.center");
    assert_eq!(w.state().session().revision(), rev);
}
