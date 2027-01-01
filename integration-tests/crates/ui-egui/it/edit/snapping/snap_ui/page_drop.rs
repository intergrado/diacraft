//! A master dragged onto a page: on a page of another scale it lands where its ghost showed, and near the middle of an empty page it is held there
//! on each axis in reach, with no line.

use super::*;

/// On a page drawn at 2 to 1 a master's size is drawing units: the new shape's box is half as many paper inches, and the ghost is snapped as that box (the command divides the
/// size by the page's scale). The target is 2 inches high on paper with its top at 5; the dropped rectangle (0.5 inch high on paper) is held 0.03 inch over where its top
/// meets that line, and lands with its top on it, which a ghost taken for a box of 1 inch would not (its middle would come to the target's near line instead).
#[test]
fn a_drop_on_a_page_at_another_scale_lands_where_its_ghost_showed() {
    let mut w = edit_window([1280.0, 900.0]);
    no_grid(&mut w);
    let page = page_id(&w);
    run_command(&mut w, "page.scale", json!({"page": page, "paper": 1.0, "drawing": 2.0}));
    let target = drop_at(&mut w, "rectangle", 7.0, 4.0);
    run_command(&mut w, "shape.resize", json!({"id": target, "x": 5.5, "y": 3.0, "width": 3.0, "height": 2.0, "page": page}));
    assert!(near(bounds(&w, target).3, 5.0, 1e-9), "{:?}", bounds(&w, target));
    let tile = w.state().element("shapes.tile.Rectangle").unwrap().rect.center();
    let to = at(&w, 4.0, 4.78);
    move_to(&mut w, tile);
    button(&mut w, tile, true);
    for step in 1..=5 {
        move_to(&mut w, tile + (to - tile) * (step as f32 / 5.0));
    }
    let ghost = w.state().tile_preview().expect("the ghost is over the page");
    assert!(near(ghost.0, 4.0, 1e-4) && near(ghost.1, 4.75, 1e-4), "the ghost's top is on the target's top: {ghost:?}");
    release(&mut w, to);
    let made = *crate::edit::text::editing::shape_ids(&w).last().unwrap();
    let placed = bounds(&w, made);
    assert!(near(placed.3 - placed.1, 0.5, 1e-9), "the new shape is half the size on paper: {placed:?}");
    let middle = ((placed.0 + placed.2) / 2.0, (placed.1 + placed.3) / 2.0);
    assert!(near(middle.0, ghost.0, 1e-9) && near(middle.1, ghost.1, 1e-9), "the release is the ghost: {ghost:?} {placed:?}");
}

/// A master dragged onto the middle of an empty page is held in the middle while it is 5 screen pixels off, with no line, and the drop puts the shape there.
#[test]
fn a_master_held_five_pixels_off_the_middle_of_an_empty_page_stands_there_with_no_line_and_drops_there() {
    let mut w = edit_window([1280.0, 900.0]);
    no_grid(&mut w);
    let page = page_id(&w);
    let setup = read_setup(w.state().session().document().unwrap(), page).expect("the page's setup");
    let middle = (setup.width / 2.0, setup.height / 2.0);
    let across = at(&w, 1.0, 0.0).x - at(&w, 0.0, 0.0).x;
    let off = 5.0 / f64::from(across);
    let to = drag_tile(&mut w, "shapes.tile.Rectangle", (middle.0 + off, middle.1 + off));
    let ghost = w.state().tile_preview().expect("the ghost is over the page");
    assert!(near(ghost.0, middle.0, 1e-4) && near(ghost.1, middle.1, 1e-4), "the ghost is in the middle: {ghost:?}, not {middle:?}");
    work::reset();
    w.step();
    assert_eq!(work::work().marks_painted, 0, "no line is painted: {:?}", work::work());
    release(&mut w, to);
    let made = *crate::edit::text::editing::shape_ids(&w).last().expect("the drop made a shape");
    let placed = bounds(&w, made);
    let landed = ((placed.0 + placed.2) / 2.0, (placed.1 + placed.3) / 2.0);
    assert!(near(landed.0, middle.0, 1e-9) && near(landed.1, middle.1, 1e-9), "the drop puts the shape in the middle: {landed:?} {placed:?}");
    let snap = w.state().last_snap().expect("the drop was sent with snap");
    assert!(snap["hits"].as_array().is_some_and(Vec::is_empty) && snap["marks"].as_array().is_some_and(Vec::is_empty), "no line and no mark: {snap}");
}

/// A master held 5 screen pixels left and 200 above the middle of an empty page stands in the middle across and keeps its height, with no line across;
/// the drop puts the shape there.
#[test]
fn a_master_held_five_pixels_left_and_two_hundred_above_the_middle_stands_in_the_middle_across_and_keeps_its_height() {
    let mut w = edit_window([1280.0, 900.0]);
    no_grid(&mut w);
    let page = page_id(&w);
    let setup = read_setup(w.state().session().document().unwrap(), page).expect("the page's setup");
    let middle = (setup.width / 2.0, setup.height / 2.0);
    let across = at(&w, 1.0, 0.0).x - at(&w, 0.0, 0.0).x;
    let off = 5.0 / f64::from(across);
    let above = 200.0 / f64::from(across);
    let to = drag_tile(&mut w, "shapes.tile.Rectangle", (middle.0 - off, middle.1 + above));
    let ghost = w.state().tile_preview().expect("the ghost is over the page");
    assert!(near(ghost.0, middle.0, 1e-4), "the ghost is in the middle across: {ghost:?}, not {}", middle.0);
    assert!(near(ghost.1, middle.1 + above, 1e-4), "the ghost keeps its height: {ghost:?}, not {}", middle.1 + above);
    work::reset();
    w.step();
    assert_eq!(work::work().marks_painted, 0, "no line is painted: {:?}", work::work());
    release(&mut w, to);
    let made = *crate::edit::text::editing::shape_ids(&w).last().expect("the drop made a shape");
    let placed = bounds(&w, made);
    let landed = ((placed.0 + placed.2) / 2.0, (placed.1 + placed.3) / 2.0);
    assert!(near(landed.0, middle.0, 1e-9), "the drop puts the shape in the middle across: {landed:?} {placed:?}");
    assert!(near(landed.1, ghost.1, 1e-9), "the drop keeps the ghost's height: {ghost:?} {landed:?} {placed:?}");
    let snap = w.state().last_snap().expect("the drop was sent with snap");
    assert!(
        snap["hits"].as_array().is_some_and(|hits| hits.iter().all(|h| h["axis"] != json!("x")))
            && snap["marks"].as_array().is_some_and(|marks| marks.iter().all(|m| m["axis"] != json!("x"))),
        "no line or mark across: {snap}"
    );
}
