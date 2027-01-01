//! Size & Position and the side handles of shapes with two ends that have a height,
//! and the handle on the bow of a drawn arc. The pointer and the keys are given to egui as a person's would be, and what is checked is the
//! document the commands changed.

use egui::Modifiers;
use serde_json::{Value, json};

use diacraft_testkit::package::shape;

use crate::edit::text::editing::{drag_with, edit_window};
use crate::files::fixture::{page_with, write};
use crate::panes::panes::{is_enabled, open, shown_in, type_in, undo};
use crate::support::{Rest, TempDir, Window, run_command};

const BOXES: [&str; 7] =
    ["pane.size.begin_x", "pane.size.begin_y", "pane.size.end_x", "pane.size.end_y", "pane.size.length", "pane.size.angle", "pane.size.height"];

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-3
}

fn execute(w: &mut Window, command: &str, params: Value) -> Value {
    let answer = w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    w.rest();
    answer
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn id_of(answer: &Value) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn drop_master(w: &mut Window, master: &str, x: f64, y: f64) -> u32 {
    let page = page_id(w);
    id_of(&execute(w, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y})))
}

/// A block arrow from `from` to `to`, `height` high.
fn block_arrow(w: &mut Window, from: (f64, f64), to: (f64, f64), height: f64) -> u32 {
    let page = page_id(w);
    let id = drop_master(w, "arrows.block-single", f64::midpoint(from.0, to.0), f64::midpoint(from.1, to.1));
    for (end, at) in [("begin", from), ("end", to)] {
        execute(w, "shape.set_end", json!({"id": id, "end": end, "x": at.0, "y": at.1, "page": page}));
    }
    set_cell(w, id, "Height", &format!("{height} in"));
    id
}

fn set_cell(w: &mut Window, id: u32, cell: &str, formula: &str) {
    let page = page_id(w);
    execute(w, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": formula, "page": page}));
}

/// A free connector between two places of the page: a line with two ends and no height.
fn connector(w: &mut Window, from: (f64, f64), to: (f64, f64)) -> u32 {
    let page = page_id(w);
    id_of(&execute(w, "connector.add", json!({"from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}, "page": page})))
}

/// The ends of line `id`: begin x and y, end x and y, in paper inches.
fn ends(w: &mut Window, id: u32) -> [f64; 4] {
    let page = page_id(w);
    let place = execute(w, "shape.placement", json!({"ids": [id], "page": page}))["shapes"][0].clone();
    let at = |end: &str, axis: &str| place[end][axis].as_f64().unwrap_or_else(|| panic!("no {end} {axis} in {place}"));
    [at("begin", "x"), at("begin", "y"), at("end", "x"), at("end", "y")]
}

fn assert_ends(w: &mut Window, id: u32, want: [f64; 4], what: &str) {
    let got = ends(w, id);
    assert!(got.iter().zip(&want).all(|(a, b)| near(*a, *b)), "{what}: shape {id} has its ends at {got:?}, not at {want:?}");
}

/// What the cell `cell` of shape `id` holds, in drawing units.
fn num(w: &mut Window, id: u32, cell: &str) -> f64 {
    let page = page_id(w);
    execute(w, "sheet.cell", json!({"id": id, "cell": cell, "page": page}))["value"].as_f64().unwrap_or_else(|| panic!("{cell} of {id}"))
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn last_step(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// The window with Size & Position open and the shapes `ids` selected, chosen in that order.
fn select_with_the_pane(w: &mut Window, ids: &[u32]) {
    w.state_mut().select(ids);
    open(w, "size_position");
    w.rest();
}

#[test]
fn a_shape_with_two_ends_shows_a_height_box_and_a_typed_one_leaves_both_ends() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = block_arrow(&mut w, (3.0, 5.0), (5.0, 5.0), 0.5);
    select_with_the_pane(&mut w, &[a]);
    for name in BOXES {
        assert!(w.state().element(name).is_some(), "{name} is shown");
    }
    assert!(w.state().element("pane.size.width").is_none(), "no Width for a shape with two ends");
    assert!(is_enabled(&w, "pane.size.height"));
    assert_eq!(shown_in(&w, "pane.size.height"), "0.5 in");
    let before = steps(&w);
    type_in(&mut w, "pane.size.height", "0.75");
    assert_eq!(shown_in(&w, "pane.size.height"), "0.75 in");
    assert!(near(num(&mut w, a, "Height"), 0.75));
    assert_ends(&mut w, a, [3.0, 5.0, 5.0, 5.0], "a new height");
    assert_eq!((steps(&w), last_step(&w).as_deref()), (before + 1, Some("Size & Position 1-D")));
    undo(&mut w);
    assert_eq!(shown_in(&w, "pane.size.height"), "0.5 in");
}

#[test]
fn a_held_height_takes_the_typing_back_and_the_status_bar_says_why() {
    let mut w = edit_window([1280.0, 900.0]);
    let dimension = drop_master(&mut w, "dimensioning-engineering.horizontal", 4.0, 5.0);
    let guarded = block_arrow(&mut w, (3.0, 3.0), (5.0, 3.0), 0.5);
    set_cell(&mut w, guarded, "Height", "GUARD(0.5 in)");
    // A lock says why. A GUARD says nothing.
    for (id, why) in [(guarded, None), (dimension, Some("locked against changes to its height"))] {
        select_with_the_pane(&mut w, &[id]);
        assert!(is_enabled(&w, "pane.size.height"), "shape {id}: the box takes the typing");
        let (was, before, said) = (shown_in(&w, "pane.size.height"), steps(&w), w.state().notice().map(str::to_owned));
        type_in(&mut w, "pane.size.height", "1");
        assert_eq!(shown_in(&w, "pane.size.height"), was, "shape {id}: the value goes back");
        assert_eq!(steps(&w), before, "shape {id}: no step");
        let refusal = w.state().pane_field_refusal("pane.size.height").unwrap_or_default().to_owned();
        match why {
            Some(why) => {
                assert!(refusal.contains(why), "shape {id}: {refusal}");
                assert!(w.state().notice().is_some_and(|said| said.contains(why)), "shape {id}: {:?}", w.state().notice());
            }
            None => {
                assert!(refusal.is_empty(), "shape {id}: {refusal}");
                assert_eq!(w.state().notice().map(str::to_owned), said, "shape {id}: nothing is said");
            }
        }
    }
}

#[test]
fn a_connector_shows_a_height_of_nothing_in_a_quiet_box() {
    let mut w = edit_window([1280.0, 900.0]);
    let id = connector(&mut w, (3.0, 5.0), (5.0, 5.0));
    select_with_the_pane(&mut w, &[id]);
    assert_eq!(shown_in(&w, "pane.size.height"), "0 in");
    assert!(!is_enabled(&w, "pane.size.height"));
}

/// Two lines, A of 1.25 in and B of 2.5 in, in both click orders; a typed length goes to each in one step.
#[test]
fn several_lines_show_the_values_of_the_primary_in_both_orders_and_a_typed_length_goes_to_each() {
    for reversed in [false, true] {
        let mut w = edit_window([1280.0, 900.0]);
        let a = connector(&mut w, (1.0, 1.0), (2.25, 1.0));
        let b = connector(&mut w, (1.0, 2.0), (3.5, 2.0));
        let order = if reversed { [b, a] } else { [a, b] };
        select_with_the_pane(&mut w, &order);
        for name in BOXES {
            assert!(w.state().element(name).is_some(), "{name} is shown for several lines");
        }
        assert!(w.state().element("pane.size.width").is_none() && w.state().element("pane.size.pin.center").is_none());
        let (length, begin_y) = if reversed { ("2.5 in", "2 in") } else { ("1.25 in", "1 in") };
        assert_eq!(
            (shown_in(&w, "pane.size.length").as_str(), shown_in(&w, "pane.size.begin_y").as_str()),
            (length, begin_y),
            "reversed: {reversed}"
        );
        let before = steps(&w);
        type_in(&mut w, "pane.size.length", "2");
        assert_ends(&mut w, a, [1.0, 1.0, 3.0, 1.0], "the first, about its begin");
        assert_ends(&mut w, b, [1.0, 2.0, 3.0, 2.0], "the second, about its begin");
        assert_eq!((steps(&w), last_step(&w).as_deref()), (before + 1, Some("Size & Position 1-D")));
        assert_eq!(shown_in(&w, "pane.size.length"), "2 in");
    }
}

/// A net round both lines lists back to front, so the back shape is primary; Select All lists front to back, so the front shape is primary.
#[test]
fn a_net_round_both_lines_shows_the_back_shape_and_select_all_the_front_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = connector(&mut w, (1.0, 1.0), (2.25, 1.0));
    let b = connector(&mut w, (1.0, 2.0), (3.5, 2.0));
    drag_with(&mut w, (0.8, 2.8), (3.8, 0.8), Modifiers::NONE);
    assert_eq!(w.state().selection(), &[a, b], "the net lists back to front");
    open(&mut w, "size_position");
    w.rest();
    assert_eq!(shown_in(&w, "pane.size.length"), "1.25 in");
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    assert_eq!(w.state().selection(), &[b, a], "Select All lists front to back");
    assert_eq!(shown_in(&w, "pane.size.length"), "2.5 in");
}

#[test]
fn a_height_an_angle_and_a_place_typed_for_several_lines_go_to_each_in_one_step_each() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = block_arrow(&mut w, (3.0, 3.0), (5.0, 3.0), 0.5);
    let b = block_arrow(&mut w, (3.0, 6.0), (5.0, 6.0), 0.5);
    select_with_the_pane(&mut w, &[a, b]);
    let before = steps(&w);
    type_in(&mut w, "pane.size.height", "0.75");
    assert!(near(num(&mut w, a, "Height"), 0.75) && near(num(&mut w, b, "Height"), 0.75));
    assert_eq!((steps(&w), last_step(&w).as_deref()), (before + 1, Some("Size & Position 1-D")));
    type_in(&mut w, "pane.size.begin_x", "2");
    assert_ends(&mut w, a, [2.0, 3.0, 5.0, 3.0], "the begin of the first");
    assert_ends(&mut w, b, [2.0, 6.0, 5.0, 6.0], "the begin of the second");
    assert_eq!((steps(&w), last_step(&w).as_deref()), (before + 2, Some("Size & Position 1-D")));
    type_in(&mut w, "pane.size.angle", "90");
    // The cell reads in degrees.
    assert!(near(num(&mut w, a, "Angle"), 90.0), "{}", num(&mut w, a, "Angle"));
    assert!(near(num(&mut w, b, "Angle"), 90.0), "{}", num(&mut w, b, "Angle"));
    assert_eq!((steps(&w), last_step(&w).as_deref()), (before + 3, Some("Size & Position 1-D")));
}

#[test]
fn a_drag_of_the_handle_in_the_middle_of_a_long_side_makes_the_shape_twice_as_much_higher() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = block_arrow(&mut w, (1.0, 3.0), (3.0, 3.0), 0.5);
    w.state_mut().select(&[a]);
    w.rest();
    // The upper handle up by 0.25 in; the same however far along the drag goes; the lower handle down by 0.25 in.
    for (from, to) in [((2.0, 3.25), (2.0, 3.5)), ((2.0, 3.25), (2.4, 3.5)), ((2.0, 2.75), (2.0, 2.5))] {
        let before = steps(&w);
        drag_with(&mut w, from, to, Modifiers::NONE);
        assert!(near(num(&mut w, a, "Height"), 1.0), "from {from:?} to {to:?}: {}", num(&mut w, a, "Height"));
        assert_ends(&mut w, a, [1.0, 3.0, 3.0, 3.0], "the ends stay");
        assert_eq!((steps(&w), last_step(&w).as_deref()), (before + 1, Some("Size Object")), "one step");
        undo(&mut w);
        assert!(near(num(&mut w, a, "Height"), 0.5));
    }
}

/// A drag from the place of the upper side handle of a block arrow from (`from`, 3) to (`to`, 3), 0.5 in high, after `ready` has had its
/// way with the shape. → the height it has after the drag, and whether the step is Size Object.
fn drag_of_the_upper_side(from: f64, to: f64, ready: impl Fn(&mut Window, u32)) -> (f64, bool) {
    let mut w = edit_window([1280.0, 900.0]);
    let a = block_arrow(&mut w, (from, 3.0), (to, 3.0), 0.5);
    ready(&mut w, a);
    w.state_mut().select(&[a]);
    w.rest();
    let mid = f64::midpoint(from, to);
    drag_with(&mut w, (mid, 3.25), (mid, 3.5), Modifiers::NONE);
    let height = num(&mut w, a, "Height");
    (height, last_step(&w).as_deref() == Some("Size Object"))
}

#[test]
fn a_shape_whose_height_is_held_and_one_shorter_than_three_handles_have_no_side_handles() {
    let guarded = drag_of_the_upper_side(1.0, 3.0, |w, id| set_cell(w, id, "Height", "GUARD(0.5 in)"));
    let locked = drag_of_the_upper_side(1.0, 3.0, |w, id| set_cell(w, id, "LockHeight", "1"));
    // Three handles are 36 points, 0.375 in at 100 percent.
    let short = drag_of_the_upper_side(3.0, 3.3, |_, _| {});
    for (what, (height, sized)) in [("guarded", guarded), ("locked", locked), ("short", short)] {
        assert!(near(height, 0.5) && !sized, "{what}: {height} {sized}");
    }
}

#[test]
fn a_shape_with_two_ends_keeps_the_handles_at_its_ends() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = block_arrow(&mut w, (1.0, 3.0), (3.0, 3.0), 0.5);
    w.state_mut().select(&[a]);
    w.rest();
    drag_with(&mut w, (3.0, 3.0), (4.0, 3.0), Modifiers::NONE);
    assert_ends(&mut w, a, [1.0, 3.0, 4.0, 3.0], "the end handle");
    run_command(&mut w, "edit.undo", json!({}));
    assert_ends(&mut w, a, [1.0, 3.0, 3.0, 3.0], "one Undo");
}

/// A drawn arc from `from` to `to` through `apex`, made by bending a drawn line.
fn drawn_arc(w: &mut Window, from: (f64, f64), to: (f64, f64), apex: (f64, f64)) -> u32 {
    let page = page_id(w);
    let line = id_of(&execute(w, "shape.draw", json!({"page": page, "tool": "line", "points": [[from.0, from.1], [to.0, to.1]]})));
    execute(w, "shape.segment_bend", json!({"id": line, "section": 0, "row": 2, "x": apex.0, "y": apex.1, "page": page}));
    line
}

/// The arc's row of the drawn line `id`, as `shape.vertices` lists it.
fn arc_row(w: &mut Window, id: u32) -> Value {
    let page = page_id(w);
    execute(w, "shape.vertices", json!({"id": id, "page": page}))["sections"][0]["rows"][1].clone()
}

/// The control point at the middle of the arc of the drawn line `id`.
fn apex(w: &mut Window, id: u32) -> (f64, f64) {
    let row = arc_row(w, id);
    let at = |axis: &str| row["control"][axis].as_f64().unwrap_or_else(|| panic!("no control point in {row}"));
    (at("x"), at("y"))
}

#[test]
fn a_drag_of_the_handle_on_a_bow_changes_the_height_of_the_arc_with_both_ends_kept() {
    let mut w = edit_window([1280.0, 900.0]);
    let a = drawn_arc(&mut w, (2.0, 3.0), (4.0, 3.0), (3.0, 3.5));
    w.state_mut().select(&[a]);
    w.rest();
    // Up by 0.25 in; the same however far along the drag goes; through the chord to the other side; to nothing.
    for (to, want) in [((3.0, 3.75), 3.75), ((3.4, 3.75), 3.75), ((3.0, 2.5), 2.5), ((3.0, 3.0), 3.0)] {
        let before = steps(&w);
        drag_with(&mut w, (3.0, 3.5), to, Modifiers::NONE);
        let got = apex(&mut w, a);
        assert!(near(got.0, 3.0) && near(got.1, want), "to {to:?}: the arc's middle is {got:?}");
        assert!(near(num(&mut w, a, "Height"), (want - 3.0).abs()), "to {to:?}: {}", num(&mut w, a, "Height"));
        assert_ends(&mut w, a, [2.0, 3.0, 4.0, 3.0], "the ends stay");
        assert_eq!(arc_row(&mut w, a)["kind"], "EllipticalArcTo", "the file holds the same kind of row");
        assert_eq!((steps(&w), last_step(&w).as_deref()), (before + 1, Some("Size Object")), "one step");
        undo(&mut w);
        assert!(near(num(&mut w, a, "Height"), 0.5));
    }
    // A bow of nothing is a straight line, which keeps its handle.
    drag_with(&mut w, (3.0, 3.5), (3.0, 3.0), Modifiers::NONE);
    drag_with(&mut w, (3.0, 3.0), (3.0, 3.25), Modifiers::NONE);
    assert!(near(num(&mut w, a, "Height"), 0.25), "{}", num(&mut w, a, "Height"));
    assert_ends(&mut w, a, [2.0, 3.0, 4.0, 3.0], "the ends stay");
}

#[test]
fn the_arc_tools_arc_has_the_handle_on_its_bow_and_keeps_its_axes() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    let a = id_of(&execute(&mut w, "shape.draw", json!({"page": page, "tool": "arc", "points": [[2.0, 5.0], [4.0, 6.0]]})));
    let (was, axes) = (apex(&mut w, a), arc_row(&mut w, a)["ellipse"].clone());
    let height = num(&mut w, a, "Height");
    // Square to the chord from (2, 5) to (4, 6), away from it, by 0.25 in.
    let chord = (2.0_f64, 1.0_f64);
    let length = chord.0.hypot(chord.1);
    let mut normal = (-chord.1 / length, chord.0 / length);
    if (was.0 - 3.0) * normal.0 + (was.1 - 5.5) * normal.1 < 0.0 {
        normal = (-normal.0, -normal.1);
    }
    w.state_mut().select(&[a]);
    w.rest();
    // Alt holds the snap off, so that the pointer goes exactly where it is sent.
    drag_with(&mut w, was, (was.0 + 0.25 * normal.0, was.1 + 0.25 * normal.1), Modifiers::ALT);
    assert!(num(&mut w, a, "Height") > height + 0.2, "{} was {height}", num(&mut w, a, "Height"));
    assert_ends(&mut w, a, [2.0, 5.0, 4.0, 6.0], "the ends stay");
    let now = arc_row(&mut w, a)["ellipse"].clone();
    for key in ["angle", "ratio"] {
        assert!(near(now[key].as_f64().unwrap_or(-1.0), axes[key].as_f64().unwrap_or(-2.0)), "{key}: {now} and {axes}");
    }
    assert_eq!(last_step(&w).as_deref(), Some("Size Object"));
}

#[test]
fn a_line_an_arrow_a_path_of_two_segments_and_the_sides_of_an_arc_have_no_such_handle() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    let line = id_of(&execute(&mut w, "shape.draw", json!({"page": page, "tool": "line", "points": [[1.0, 1.0], [3.0, 1.0]]})));
    let path = id_of(&execute(&mut w, "shape.draw", json!({"page": page, "tool": "line", "points": [[1.0, 2.0], [2.0, 2.5]]})));
    execute(&mut w, "shape.draw", json!({"page": page, "tool": "line", "continue": path, "points": [[2.0, 2.5], [3.0, 2.0]]}));
    let arrow = block_arrow(&mut w, (1.0, 6.0), (3.0, 6.0), 0.5);
    let arc = drawn_arc(&mut w, (1.0, 4.0), (3.0, 4.0), (2.0, 4.5));
    // The arc has no handle at its long sides: a drag from the middle of the side on its chord moves it or draws a net.
    for (id, from, to) in [(line, (2.0, 1.0), (2.0, 1.4)), (path, (2.0, 2.5), (2.0, 2.9)), (arc, (2.0, 4.0), (2.0, 3.6))] {
        w.state_mut().select(&[id]);
        w.rest();
        drag_with(&mut w, from, to, Modifiers::NONE);
        assert_ne!(last_step(&w).as_deref(), Some("Size Object"), "shape {id}");
    }
    // A block arrow keeps its two side handles and no third one on a bow.
    w.state_mut().select(&[arrow]);
    w.rest();
    assert!(near(num(&mut w, arrow, "Height"), 0.5));
}

/// A drawing with one line with two ends, of no master, whose path is `rows` short segments from (1, 4) to (6, 4).
fn file_with_a_long_line(rows: u32) -> Vec<u8> {
    let step = 5.0 / f64::from(rows - 1);
    let mut path = String::from(r#"<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>"#);
    for n in 1..rows {
        let (x, y) = (step * f64::from(n), if n % 2 == 0 { 0.0 } else { 0.25 });
        path.push_str(&format!(r#"<Row T="LineTo" IX="{}"><Cell N="X" V="{x}"/><Cell N="Y" V="{y}"/></Row>"#, n + 1));
    }
    let cells = [
        ("BeginX", 1.0),
        ("BeginY", 4.0),
        ("EndX", 6.0),
        ("EndY", 4.0),
        ("PinX", 3.5),
        ("PinY", 4.0),
        ("Width", 5.0),
        ("Height", 0.25),
        ("LocPinX", 2.5),
        ("LocPinY", 0.0),
        ("Angle", 0.0),
        ("LinePattern", 1.0),
    ];
    let cells: String = cells.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#)).collect();
    page_with(&shape(1, &format!(r#"{cells}<Section N="Geometry" IX="0">{path}</Section>"#)))
}

/// A still frame with a long line selected lists none of its points: the handles ask the shape of its path first.
#[test]
fn a_still_frame_with_a_long_line_selected_lists_none_of_its_points() {
    let dir = TempDir::new("long-line-frame");
    let path = write(dir.path(), "long.vsdx", &file_with_a_long_line(2_000));
    let mut w = edit_window([1280.0, 900.0]);
    execute(&mut w, "file.open", json!({"path": path}));
    w.state_mut().select(&[1]);
    w.rest();
    diacraft_doc::work::reset();
    w.step();
    let rows = diacraft_doc::work::rows_merged();
    assert!(rows < 1_000, "a still frame read {rows} rows of a line of 2,000");
}

/// Pictures of the window for a person to look at, light and dark, written to the folder `THICKLINES_SHOTS` names: a block arrow with its
/// side handles and its Height box, several lines with the boxes of the first chosen, a wall, a connector and a drawn arc with the
/// handle on its bow. Not a test of anything.
#[test]
#[ignore = "writes pictures of the window to THICKLINES_SHOTS"]
fn a_look_at_the_shapes_with_two_ends() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("THICKLINES_SHOTS").expect("THICKLINES_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, [1280.0, 800.0], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        // Right of the stencil pane and left of Size & Position, so that every mark is in view.
        let arrow = block_arrow(&mut w, (3.0, 6.0), (5.0, 6.0), 0.5);
        let second = block_arrow(&mut w, (3.0, 4.75), (5.5, 4.75), 0.75);
        let wall = drop_master(&mut w, "walls-shell-structure.exterior-wall", 4.0, 2.5);
        let line = connector(&mut w, (6.0, 6.0), (8.0, 7.0));
        let arc = drawn_arc(&mut w, (6.0, 3.5), (8.0, 3.5), (7.0, 4.25));
        let pictures =
            [("block-arrow", vec![arrow]), ("several", vec![second, arrow]), ("wall", vec![wall]), ("connector", vec![line]), ("arc", vec![arc])];
        for (name, ids) in pictures {
            select_with_the_pane(&mut w, &ids);
            w.rest();
            save_png(&dir.join(format!("{name}-{theme}.png")), paint(&w, &textures));
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}
