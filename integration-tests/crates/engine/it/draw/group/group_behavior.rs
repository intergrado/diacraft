//! The Behavior tab's boxes as cells: `shape.behavior` says what each box reads and which boxes fit a shape, and
//! `shape.set_behavior` writes only what changed, each as a cell of the shape's own, in one undo step named Shape behavior.

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::draw::protect::protect::box_at;
use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::stencil::store::stencil_open::Dir;
use crate::{bad_params_msg, blank_session, run, snapshot};

/// The numbers a member holds, in this order.
const MEMBER_CELLS: [&str; 8] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX"];

fn shape_of(d: &Document, id: u32) -> &diacraft_doc::Shape {
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"))).unwrap()
}

/// The cells a shape holds of its own, by name, with their text.
fn own_cells(d: &Document, id: u32) -> Vec<(String, String)> {
    let mut cells: Vec<(String, String)> = shape_of(d, id)
        .sheet
        .cells
        .iter()
        .map(|(name, cell)| (name.as_str().to_owned(), cell.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default()))
        .collect();
    cells.sort();
    cells
}

/// What a cell of the shape's own holds as a number.
fn own(d: &Document, id: u32, name: &str) -> Option<f64> {
    shape_of(d, id).sheet.cell(name)?.value.as_ref()?.number()
}

/// Writes a cell of a shape's own, as a person's edit of the ShapeSheet would.
fn put(s: &mut Session, id: u32, name: &str, value: f64) {
    s.edit("test cell", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).expect("the shape"));
        d.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Value(CellValue::from_text(&value.to_string())), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

/// A group of two rectangles, 2 by 1 inches, and its members.
fn group_of_two(s: &mut Session) -> (u32, u32, u32) {
    let a = box_at(s, 2.0, 2.0);
    let b = box_at(s, 5.0, 2.0);
    let g = id_of(&run(s, "shape.group", json!({"ids": [a, b]})));
    (g, a, b)
}

fn read(s: &mut Session, id: u32) -> Json {
    run(s, "shape.behavior", json!({"ids": [id]}))["shapes"][0].clone()
}

fn fits(shape: &Json) -> Vec<&str> {
    shape["fits"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect()
}

fn refused(s: &mut Session, params: Json) -> String {
    let before = snapshot(s);
    let e = s.execute("shape.set_behavior", &params).expect_err("the call is refused");
    let now = snapshot(s);
    assert_eq!((now.document, now.undo_steps, now.revision), (before.document, before.undo_steps, before.revision), "a refusal changes nothing");
    bad_params_msg(&e).to_owned()
}

/// A group with no cells of its own reads the starting values of the tab.
#[test]
fn a_plain_group_reads_the_starting_values_of_the_tab() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    let b = read(&mut s, g);
    for (key, want) in [
        ("show_handles", json!(true)),
        ("show_control_handles", json!(true)),
        ("show_box", json!(true)),
        ("in_group", json!("group")),
        ("non_printing", json!(false)),
        ("joins_groups", json!(false)),
        ("select", json!("group_first")),
        ("own_content", json!("front")),
        ("edit_group_text", json!(true)),
        ("snap_to_members", json!(true)),
        ("takes_drops", json!(false)),
    ] {
        assert_eq!(b[key], want, "{key}: {b}");
    }
    assert_eq!(
        fits(&b),
        [
            "show_handles",
            "show_control_handles",
            "show_box",
            "in_group",
            "splits",
            "non_printing",
            "joins_groups",
            "select",
            "own_content",
            "edit_group_text",
            "snap_to_members",
            "takes_drops"
        ],
        "a group fits every box but the connector's"
    );
}

/// A lone rectangle has the group boxes greyed (they do not fit it) and the others live.
#[test]
fn a_lone_rectangle_fits_the_boxes_that_are_not_a_groups_or_a_connectors() {
    let mut s = blank_session();
    let r = box_at(&mut s, 2.0, 2.0);
    let b = read(&mut s, r);
    assert_eq!(fits(&b), ["show_handles", "show_control_handles", "show_box", "in_group", "splits", "non_printing", "joins_groups"]);
    assert_eq!((b["show_box"].as_bool(), b["show_handles"].as_bool(), b["in_group"].as_str()), (Some(true), Some(true), Some("group")));
}

/// A connector fits the selection boxes, the printing box, the drop box and the one that lets shapes cut it.
#[test]
fn a_connector_fits_its_own_boxes() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 2.0), box_at(&mut s, 6.0, 2.0));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let read = read(&mut s, c);
    assert_eq!(fits(&read), ["show_handles", "show_control_handles", "show_box", "can_be_split", "non_printing", "joins_groups"]);
    assert_eq!(read["can_be_split"], json!(true), "a connector that nothing holds reads splittable");
    run(&mut s, "shape.set_behavior", json!({"ids": [c], "can_be_split": false, "show_handles": false}));
    assert_eq!(own(doc(&s), c, "ShapeSplittable"), Some(0.0));
    assert_eq!(own(doc(&s), c, "NoObjHandles"), Some(1.0));
}

/// Each box writes its own cell, the values the specification gives, and reads back as it was set.
#[test]
#[expect(clippy::cast_possible_truncation, reason = "the test's cell values are small whole numbers")]
fn each_box_writes_its_cell_and_reads_back() {
    let cases: [(&str, Json, &str, f64); 18] = [
        ("show_handles", json!(false), "NoObjHandles", 1.0),
        ("show_control_handles", json!(false), "NoCtlHandles", 1.0),
        ("show_box", json!(false), "NoAlignBox", 1.0),
        ("in_group", json!("reposition"), "ResizeMode", 1.0),
        ("in_group", json!("scale"), "ResizeMode", 2.0),
        ("splits", json!(false), "ShapeSplit", 0.0),
        ("non_printing", json!(true), "NonPrinting", 1.0),
        ("joins_groups", json!(true), "IsDropSource", 1.0),
        ("select", json!("group_only"), "SelectMode", 0.0),
        ("select", json!("members_first"), "SelectMode", 2.0),
        ("own_content", json!("hide"), "DisplayMode", 0.0),
        ("own_content", json!("behind"), "DisplayMode", 1.0),
        ("edit_group_text", json!(false), "IsTextEditTarget", 0.0),
        ("snap_to_members", json!(false), "IsSnapTarget", 0.0),
        ("takes_drops", json!(true), "IsDropTarget", 1.0),
        ("select", json!("Group First"), "SelectMode", 1.0),
        ("own_content", json!("FRONT"), "DisplayMode", 2.0),
        ("in_group", json!("group"), "ResizeMode", 0.0),
    ];
    for (key, value, cell, number) in cases {
        let mut s = blank_session();
        let (g, _, _) = group_of_two(&mut s);
        let mut params = json!({"ids": [g]});
        params[key] = value.clone();
        run(&mut s, "shape.set_behavior", params);
        let want = if key == "select" || key == "own_content" || key == "in_group" {
            json!(value.as_str().unwrap().to_lowercase().replace(' ', "_"))
        } else {
            value
        };
        assert_eq!(read(&mut s, g)[key], want, "{key} reads back");
        // A cell that already reads what is asked is not written: the three "back to what it read" cases write nothing.
        let written = own(doc(&s), g, cell);
        let read_already = matches!((key, number as i64), ("select", 1) | ("own_content", 2) | ("in_group", 0));
        assert_eq!(written, if read_already { None } else { Some(number) }, "{key} writes {cell}");
    }
}

/// Ticking Accept dropped shapes and OK writes `IsDropTarget` 1 and no other cell, in one undo step with the name the Placement tab's step has.
#[test]
fn ticking_one_box_writes_one_cell_in_one_undo_step() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    let before = own_cells(doc(&s), g);
    let steps = s.history().unwrap().undo_len();
    let r = run(&mut s, "shape.set_behavior", json!({"ids": [g], "takes_drops": true}));
    assert_eq!(r["changed"], 1);
    let after = own_cells(doc(&s), g);
    let new: Vec<_> = after.iter().filter(|c| !before.contains(c)).collect();
    assert_eq!(new, [&("IsDropTarget".to_owned(), "1".to_owned())], "only IsDropTarget is new");
    assert_eq!(after.len(), before.len() + 1);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Behavior Properties"));
    // The same call again writes nothing and is no step.
    let again = run(&mut s, "shape.set_behavior", json!({"ids": [g], "takes_drops": true}));
    assert_eq!(again["changed"], 0);
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(own_cells(doc(&s), g), before);
}

/// With the group and a rectangle, Add shape to groups on drop writes both and Accept dropped shapes the group only: a box that fits a shape named is written to it, and one that
/// does not is refused in words, the whole call, so the window sends each box to the shapes it fits.
#[test]
fn a_box_is_written_to_the_shapes_it_fits_and_refused_for_the_others() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    let r = box_at(&mut s, 8.0, 2.0);
    let both = run(&mut s, "shape.set_behavior", json!({"ids": [g, r], "joins_groups": true}));
    assert_eq!(both["changed"], 2);
    assert_eq!((own(doc(&s), g, "IsDropSource"), own(doc(&s), r, "IsDropSource")), (Some(1.0), Some(1.0)));
    let words = refused(&mut s, json!({"ids": [g, r], "takes_drops": true}));
    assert_eq!(words, format!("shape {r} is a two-dimensional shape with no members: `takes_drops` is for a group"));
    let words = refused(&mut s, json!({"ids": [r], "select": "group_only"}));
    assert_eq!(words, format!("shape {r} is a two-dimensional shape with no members: `select` is for a group"));
    assert_eq!(own(doc(&s), r, "SelectMode"), None);
    let ok = run(&mut s, "shape.set_behavior", json!({"ids": [g], "takes_drops": true}));
    assert_eq!(ok["changed"], 1);
}

/// A word no list has is refused in words, and a guide has no box at all.
#[test]
fn a_word_no_list_has_and_a_guide_are_refused() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    let words = refused(&mut s, json!({"ids": [g], "select": "front"}));
    assert_eq!(words, "`select` must be group_only, group_first or members_first, not `front`");
    let words = refused(&mut s, json!({"ids": [g], "own_content": "up"}));
    assert_eq!(words, "`own_content` must be hide, behind or front, not `up`");
    let words = refused(&mut s, json!({"ids": [g], "in_group": 2}));
    assert!(words.contains("`in_group`"), "{words}");
    let guide = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 5.0})));
    let words = refused(&mut s, json!({"ids": [guide], "show_box": false}));
    assert_eq!(words, format!("shape {guide} is a guide: it is an aid, and none of the boxes of the Behavior tab fits it"));
}

/// The Placement tab's boxes still refuse a connector, and the Behavior tab's do not: a call that names only boxes of the second is not a placement call.
#[test]
fn the_placement_boxes_refuse_a_connector_as_before_and_the_tab_boxes_do_not() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 2.0), box_at(&mut s, 6.0, 2.0));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let words = refused(&mut s, json!({"ids": [c], "route_through_x": true}));
    assert!(words.starts_with(&format!("shape {c} is a connector or a line: it has no placement behavior")), "{words}");
    let words = refused(&mut s, json!({"ids": [c], "show_box": false, "route_through_x": true}));
    assert!(words.starts_with(&format!("shape {c} is a connector or a line: it has no placement behavior")), "{words}");
    assert_eq!(run(&mut s, "shape.set_behavior", json!({"ids": [c], "show_box": false}))["changed"], 1);
}

/// A shape with `LockFormat` is not refused: none of these boxes is its look.
#[test]
fn a_shape_with_lock_format_takes_the_tab_boxes() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    put(&mut s, g, "LockFormat", 1.0);
    let r = run(&mut s, "shape.set_behavior", json!({"ids": [g], "select": "members_first", "own_content": "behind", "takes_drops": true}));
    assert_eq!(r["changed"], 1);
    let b = read(&mut s, g);
    assert_eq!((b["select"].as_str(), b["own_content"].as_str(), b["takes_drops"].as_bool()), (Some("members_first"), Some("behind"), Some(true)));
}

/// The cells a group has of its own, or by inheritance, are what the box reads: a cell set to 0 reads off, to 2 reads members first, and a number between reads as the choice nearest.
#[test]
fn a_box_reads_the_cell_the_shape_holds() {
    let mut s = blank_session();
    let (g, _, _) = group_of_two(&mut s);
    put(&mut s, g, "SelectMode", 0.0);
    put(&mut s, g, "DisplayMode", 1.0);
    put(&mut s, g, "IsSnapTarget", 0.0);
    put(&mut s, g, "NoAlignBox", 1.0);
    let b = read(&mut s, g);
    assert_eq!(
        (b["select"].as_str(), b["own_content"].as_str(), b["snap_to_members"].as_bool(), b["show_box"].as_bool()),
        (Some("group_only"), Some("behind"), Some(false), Some(false))
    );
}

// ---- `ResizeMode`: how a member follows a resize of its group --------------------------------

/// A rectangle drawn with the tool, whose cells are numbers (a shape with no master): its lower left (`x`, `y`), `w` by `h` inches.
fn drawn(s: &mut Session, x: f64, y: f64, w: f64, h: f64) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[x, y], [x + w, y + h]]})))
}

fn grouped(s: &mut Session, ids: &[u32]) -> u32 {
    id_of(&run(s, "shape.group", json!({"ids": ids})))
}

/// Sets the Behavior tab's Resize behavior of a shape: `group`, `reposition` or `scale`.
fn mode(s: &mut Session, id: u32, word: &str) {
    run(s, "shape.set_behavior", json!({"ids": [id], "in_group": word}));
}

fn number(s: &Session, id: u32, name: &str) -> f64 {
    num(doc(s), id, name)
}

fn resize(s: &mut Session, id: u32, (x, y): (f64, f64), (width, height): (f64, f64)) {
    run(s, "shape.resize", json!({"page": 1, "id": id, "x": x, "y": y, "width": width, "height": height}));
}

/// Writes a number in a cell of a shape, by the ShapeSheet's command.
fn set_number(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": cell, "formula": formula}));
}

fn near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1.0e-6, "{what}: {got}, not {want}");
}

fn member_numbers(s: &Session, id: u32) -> [f64; 8] {
    MEMBER_CELLS.map(|name| number(s, id, name))
}

/// A group doubling in width and a member with `Width` 1, `PinX` 0.5: `ResizeMode` 1 gives `Width` 1 and `PinX` 1, 2 gives 2 and 1, and 0 is as 2. The group comes to the
/// size asked, though its one member does not fill it.
#[test]
fn a_member_set_to_reposition_only_keeps_its_size_and_the_group_the_size_asked() {
    for (word, width) in [("reposition", 1.0), ("scale", 2.0), ("group", 2.0)] {
        let mut s = blank_session();
        let m = drawn(&mut s, 1.0, 1.0, 1.0, 1.0);
        let g = grouped(&mut s, &[m]);
        mode(&mut s, m, word);
        near(number(&s, m, "Width"), 1.0, word);
        near(number(&s, m, "PinX"), 0.5, word);
        resize(&mut s, g, (1.0, 1.0), (2.0, 1.0));
        near(number(&s, m, "Width"), width, &format!("{word}: the member's width"));
        near(number(&s, m, "PinX"), 1.0, &format!("{word}: the member's pin"));
        near(number(&s, m, "Height"), 1.0, &format!("{word}: the member's height"));
        near(number(&s, m, "LocPinX"), width / 2.0, &format!("{word}: the member's local pin"));
        near(number(&s, g, "Width"), 2.0, &format!("{word}: the group's width"));
        near(number(&s, g, "Height"), 1.0, &format!("{word}: the group's height"));
    }
}

/// The size a person gave wins over the box of the members: a member that keeps its size at the edge stands over it when the group shrinks, and does not reach it when the group grows. A later edit of a
/// member leaves the frame, as for any frame a person set.
#[test]
fn a_group_keeps_the_size_asked_when_a_member_that_keeps_its_size_does_not_fill_it() {
    for (width, pin, span) in [(1.5, 1.25, (0.75, 1.75)), (6.0, 5.0, (4.5, 5.5))] {
        let mut s = blank_session();
        let a = drawn(&mut s, 3.0, 1.0, 1.0, 1.0);
        let b = drawn(&mut s, 1.0, 1.0, 1.0, 1.0);
        let g = grouped(&mut s, &[a, b]);
        mode(&mut s, a, "reposition");
        near(number(&s, g, "Width"), 3.0, "the group before");
        resize(&mut s, g, (1.0, 1.0), (width, 1.0));
        near(number(&s, g, "Width"), width, "the group");
        near(number(&s, g, "PinX") - number(&s, g, "LocPinX"), 1.0, "the group's left edge");
        near(number(&s, a, "Width"), 1.0, "a keeps its width");
        near(number(&s, a, "PinX"), pin, "a's pin goes with the stretch");
        assert_eq!((number(&s, a, "PinX") - 0.5, number(&s, a, "PinX") + 0.5), span, "where a stands in the group");
        near(number(&s, b, "Width"), width / 3.0, "b is scaled");
        let _ = run(&mut s, "shape.move", json!({"ids": [b], "dx": -0.25, "dy": 0.0, "page": 1}));
        near(number(&s, g, "Width"), width, "a later move of a member leaves the frame the person gave");
    }
}

/// A member's own `ResizeMode` says alone: at 0 ("use group's setting"), at 2 and at a number that is none of the three it scales with its group, whatever the group's own mode, and the cell stays.
#[test]
fn a_member_at_0_or_another_number_scales_with_its_group_whatever_the_groups_own_mode() {
    for group_word in ["reposition", "scale", "group"] {
        for cell in [None, Some("2"), Some("3"), Some("-1"), Some("255")] {
            let mut s = blank_session();
            let m = drawn(&mut s, 1.0, 1.0, 1.0, 1.0);
            let g = grouped(&mut s, &[m]);
            if let Some(value) = cell {
                set_number(&mut s, m, "ResizeMode", value);
            }
            mode(&mut s, g, group_word);
            resize(&mut s, g, (1.0, 1.0), (2.0, 1.0));
            near(number(&s, m, "Width"), 2.0, &format!("group {group_word}, member {cell:?}"));
            near(number(&s, m, "PinX"), 1.0, &format!("group {group_word}, member {cell:?}: the pin"));
            if let Some(value) = cell {
                near(number(&s, m, "ResizeMode"), value.parse().unwrap(), "the cell stays");
            }
        }
    }
}

/// A member `m` in the group `inner`, which stands in `outer` beside `n`, each group with its own mode.
fn nested(outer_word: &str, inner_word: &str) -> (Session, [u32; 4]) {
    let mut s = blank_session();
    let m = drawn(&mut s, 1.0, 1.0, 1.0, 1.0);
    let inner = grouped(&mut s, &[m]);
    let n = drawn(&mut s, 3.0, 1.0, 1.0, 1.0);
    let outer = grouped(&mut s, &[inner, n]);
    mode(&mut s, outer, outer_word);
    mode(&mut s, inner, inner_word);
    (s, [outer, inner, m, n])
}

/// In a group in a group, too, each member's own mode says alone. A group at 1 that is a member of another keeps its size when the outer one is resized, so nothing in it changes.
#[test]
fn a_group_in_a_group_scales_a_member_at_0_whatever_the_groups_round_it_say() {
    // The inner group itself resized to twice its width: its member, at 0, doubles.
    for (outer_word, inner_word) in [("reposition", "group"), ("group", "reposition"), ("reposition", "reposition"), ("scale", "group")] {
        let (mut s, [_, inner, m, _]) = nested(outer_word, inner_word);
        resize(&mut s, inner, (1.0, 1.0), (2.0, 1.0));
        near(number(&s, inner, "Width"), 2.0, &format!("{outer_word}/{inner_word}: the inner group"));
        near(number(&s, m, "Width"), 2.0, &format!("{outer_word}/{inner_word}: the member"));
        near(number(&s, m, "PinX"), 1.0, &format!("{outer_word}/{inner_word}: the member's pin"));
    }
    // The outer group resized to twice its width: (outer's mode, inner's mode, the inner group's width, which is its member's too). The other member, at 0, is scaled.
    for (outer_word, inner_word, inner_width) in [
        ("reposition", "reposition", 1.0),
        ("scale", "reposition", 1.0),
        ("reposition", "group", 2.0),
        ("reposition", "scale", 2.0),
        ("group", "group", 2.0),
    ] {
        let (mut s, [outer, inner, m, n]) = nested(outer_word, inner_word);
        resize(&mut s, outer, (1.0, 1.0), (6.0, 1.0));
        let what = format!("{outer_word}/{inner_word}");
        near(number(&s, outer, "Width"), 6.0, &format!("{what}: the outer group"));
        near(number(&s, inner, "Width"), inner_width, &format!("{what}: the inner group"));
        near(number(&s, inner, "PinX"), 1.0, &format!("{what}: the inner group's pin"));
        near(number(&s, m, "Width"), inner_width, &format!("{what}: the member"));
        near(number(&s, m, "PinX"), inner_width / 2.0, &format!("{what}: the member's pin"));
        near(number(&s, n, "Width"), 2.0, &format!("{what}: the other member"));
        near(number(&s, n, "PinX"), 5.0, &format!("{what}: the other member's pin"));
    }
}

/// A member turned by 45 degrees and one flipped keep their size, angle and flips, and their pins go by the stretch of each page axis.
#[test]
fn a_turned_and_a_flipped_member_keep_their_size_and_angle_and_move_their_pins() {
    let mut s = blank_session();
    let turned = drawn(&mut s, 1.0, 1.0, 2.0, 1.0);
    let flipped = drawn(&mut s, 5.0, 1.0, 2.0, 1.0);
    let scaled = drawn(&mut s, 1.0, 4.0, 1.0, 1.0);
    run(&mut s, "shape.rotate", json!({"ids": [turned], "angle": 45.0, "page": 1}));
    run(&mut s, "shape.flip", json!({"ids": [flipped], "axis": "horizontal", "page": 1}));
    let g = grouped(&mut s, &[turned, flipped, scaled]);
    mode(&mut s, turned, "reposition");
    mode(&mut s, flipped, "reposition");
    let (was_turned, was_flipped) = (member_numbers(&s, turned), member_numbers(&s, flipped));
    let origin = (number(&s, g, "PinX") - number(&s, g, "LocPinX"), number(&s, g, "PinY") - number(&s, g, "LocPinY"));
    let (w, h) = (number(&s, g, "Width"), number(&s, g, "Height"));
    resize(&mut s, g, origin, (w * 2.0, h * 3.0));
    for (id, was) in [(turned, was_turned), (flipped, was_flipped)] {
        let now = member_numbers(&s, id);
        near(now[0], was[0] * 2.0, "PinX");
        near(now[1], was[1] * 3.0, "PinY");
        for (k, cell) in MEMBER_CELLS.iter().enumerate().skip(2) {
            near(now[k], was[k], cell);
        }
    }
    near(number(&s, scaled, "Width"), 2.0, "the other member is scaled");
    near(number(&s, scaled, "Height"), 3.0, "the other member is scaled");
}

/// Several shapes resized as one, and `shape.size`, follow the same rule as `shape.resize` with one `id`.
#[test]
fn a_resize_of_several_shapes_and_shape_size_keep_a_reposition_only_member_too() {
    let fixture = || {
        let mut s = blank_session();
        let a = drawn(&mut s, 1.0, 1.0, 1.0, 1.0);
        let b = drawn(&mut s, 3.0, 1.0, 1.0, 1.0);
        let g = grouped(&mut s, &[a, b]);
        let other = drawn(&mut s, 5.0, 1.0, 1.0, 1.0);
        mode(&mut s, a, "reposition");
        (s, [g, a, b, other])
    };
    let (mut s, [g, a, b, other]) = fixture();
    run(&mut s, "shape.resize", json!({"page": 1, "ids": [g, other], "x": 1.0, "y": 1.0, "width": 10.0, "height": 2.0}));
    near(number(&s, g, "Width"), 6.0, "several: the group");
    near(number(&s, a, "Width"), 1.0, "several: the member that repositions keeps its width");
    near(number(&s, a, "Height"), 1.0, "several: and its height");
    near(number(&s, b, "Width"), 2.0, "several: the other member");
    near(number(&s, a, "PinX"), 1.0, "several: the pin is carried");
    near(number(&s, other, "Width"), 2.0, "several: the other shape");

    let (mut s, [g, a, b, _]) = fixture();
    run(&mut s, "shape.size", json!({"page": 1, "ids": [g], "width": 6.0, "height": 2.0}));
    near(number(&s, g, "Width"), 6.0, "size: the group");
    near(number(&s, g, "PinX"), 2.5, "size: the group keeps its pin");
    near(number(&s, a, "Width"), 1.0, "size: the member that repositions");
    near(number(&s, a, "PinX"), 1.0, "size: its pin goes");
    near(number(&s, b, "Width"), 2.0, "size: the other member");
}

/// A text box and a picture keep their size as a rectangle does; a line is carried by its ends whatever its mode says; undo takes the whole resize back.
#[test]
fn a_text_box_and_a_picture_keep_their_size_and_a_line_is_carried_by_its_ends() {
    let dir = Dir::new();
    let picture_file = dir.write("small.png", &crate::draw::pictures::pictures::real_png(4, 2));
    let mut s = blank_session();
    let text = id_of(&run(&mut s, "text.box", json!({"page": 1, "x": 2.0, "y": 2.0, "width": 1.0, "height": 0.5, "text": "kept"})));
    let picture = id_of(&run(&mut s, "insert.picture", json!({"path": picture_file, "x": 4.0, "y": 2.0, "width": 1.0, "height": 0.5})));
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.5, 3.0], [4.5, 4.0]]})));
    let g = grouped(&mut s, &[text, picture, line]);
    mode(&mut s, text, "reposition");
    mode(&mut s, picture, "reposition");
    set_number(&mut s, line, "ResizeMode", "1");
    let origin = (number(&s, g, "PinX") - number(&s, g, "LocPinX"), number(&s, g, "PinY") - number(&s, g, "LocPinY"));
    let (w, h) = (number(&s, g, "Width"), number(&s, g, "Height"));
    let pins = [text, picture].map(|id| (number(&s, id, "PinX"), number(&s, id, "PinY")));
    let ends = ["BeginX", "BeginY", "EndX", "EndY"].map(|name| number(&s, line, name));
    let before = snapshot(&s).document;
    resize(&mut s, g, origin, (w * 2.0, h * 2.0));
    for ((id, what), (px, py)) in [(text, "text"), (picture, "picture")].into_iter().zip(pins) {
        near(number(&s, id, "Width"), 1.0, &format!("{what}: width"));
        near(number(&s, id, "Height"), 0.5, &format!("{what}: height"));
        near(number(&s, id, "PinX"), px * 2.0, &format!("{what}: pin x"));
        near(number(&s, id, "PinY"), py * 2.0, &format!("{what}: pin y"));
    }
    for (name, was) in ["BeginX", "BeginY", "EndX", "EndY"].iter().zip(ends) {
        near(number(&s, line, name), was * 2.0, &format!("line: {name} is carried"));
    }
    near(number(&s, g, "Width"), w * 2.0, "the group has the size asked");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before, "one undo step takes it all back");
}

/// The last: a member of a file whose size is tied to its group's by a formula goes on following the tie, whatever its mode (ours): the cell is data. The member stands between two others, so the
/// formula, which gives the width it has, moves no edge of the group.
#[test]
fn a_size_held_as_a_formula_of_the_group_follows_the_group_whatever_the_mode() {
    let mut s = blank_session();
    let left = drawn(&mut s, 1.0, 1.0, 1.0, 1.0);
    let m = drawn(&mut s, 3.0, 1.0, 1.0, 1.0);
    let right = drawn(&mut s, 5.0, 1.0, 1.0, 1.0);
    let g = grouped(&mut s, &[left, m, right]);
    let text = format!("Sheet.{g}!Width*0.2");
    set_number(&mut s, m, "Width", &text);
    set_number(&mut s, m, "ResizeMode", "1");
    near(number(&s, m, "Width"), 1.0, "the tie before");
    resize(&mut s, g, (1.0, 1.0), (10.0, 1.0));
    near(number(&s, m, "Width"), 2.0, "the tie after");
    near(number(&s, m, "Height"), 1.0, "its height follows a height that is what it was");
    near(number(&s, left, "Width"), 2.0, "the others are scaled");
    assert_eq!(formula(&s, m, "Width").as_deref(), Some(text.as_str()), "the formula stays");
}

/// What the resize left is what the drawing reads back from `.diacraft`, `.vsdx` and `.odg`: the member's size, the mode and the group's size that the person gave.
#[test]
fn a_resized_group_with_a_reposition_only_member_reads_back_as_it_was_saved() {
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = blank_session();
        let a = drawn(&mut s, 3.0, 1.0, 1.0, 1.0);
        let b = drawn(&mut s, 1.0, 1.0, 1.0, 1.0);
        let g = grouped(&mut s, &[a, b]);
        mode(&mut s, a, "reposition");
        resize(&mut s, g, (1.0, 1.0), (6.0, 1.0));
        let path = dir.path(&format!("resized.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::new();
        run(&mut again, "file.open", json!({ "path": path }));
        let page = doc(&again).pages.get(0).unwrap();
        let group = page.shapes.iter().find(|shape| !shape.children.is_empty()).expect("the group");
        let members: Vec<u32> = group.children.iter().map(|shape| shape.id).collect();
        assert_eq!(members.len(), 2, "{extension}");
        let id = group.id;
        // A drawing in OpenDocument form writes lengths in centimetres.
        let close = |got: f64, want: f64, what: &str| assert!((got - want).abs() < 1.0e-4, "{extension}: {what}: {got}, not {want}");
        close(number(&again, id, "Width"), 6.0, "the group's width");
        close(number(&again, members[0], "Width"), 1.0, "the member that repositions");
        close(number(&again, members[1], "Width"), 2.0, "the member that scales");
        close(number(&again, members[0], "ResizeMode"), 1.0, "the mode");
    }
}

// ---- a member made from a master, whose size is tied to its group --------------------------------------------------------------------------------

/// The formula a shape holds itself in a cell, if it holds one.
fn formula(s: &Session, id: u32, name: &str) -> Option<String> {
    shape_of(doc(s), id).sheet.cell(name).and_then(|cell| cell.formula.text().map(str::to_owned))
}

/// Two dropped rectangles, `a` and `b`, and nothing else done.
fn two_dropped() -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 2.0);
    (s, a, b)
}

/// Resizes the group `g` to twice its width and height from its lower left corner.
fn double(s: &mut Session, g: u32) {
    let origin = (number(s, g, "PinX") - number(s, g, "LocPinX"), number(s, g, "PinY") - number(s, g, "LocPinY"));
    let size = (number(s, g, "Width") * 2.0, number(s, g, "Height") * 2.0);
    resize(s, g, origin, size);
}

#[test]
fn a_dropped_shape_set_to_reposition_only_before_it_is_grouped_takes_no_size_tie_and_keeps_its_size() {
    let (mut s, a, b) = two_dropped();
    mode(&mut s, a, "reposition");
    let g = grouped(&mut s, &[a, b]);
    let tie = |name: &str| format!("Sheet.{g}!{name}*");
    for name in ["Width", "Height"] {
        assert_eq!(formula(&s, a, name), None, "{name}: no size tie");
        assert!(formula(&s, b, name).is_some_and(|f| f.starts_with(&tie(name))), "{name}: the other member is tied");
    }
    assert!(formula(&s, a, "PinX").is_some_and(|f| f.starts_with(&tie("Width"))), "its place is tied, so it goes with the group");
    let (was, other) = ([number(&s, a, "Width"), number(&s, a, "Height")], number(&s, b, "Width"));
    let pin = number(&s, a, "PinX");
    double(&mut s, g);
    near(number(&s, a, "Width"), was[0], "a keeps its width");
    near(number(&s, a, "Height"), was[1], "a keeps its height");
    near(number(&s, a, "PinX"), pin * 2.0, "a's pin goes with the group");
    near(number(&s, b, "Width"), other * 2.0, "b is scaled");
}

#[test]
fn choosing_reposition_only_writes_numbers_over_the_size_ties_and_undo_gives_them_back() {
    let (mut s, a, b) = two_dropped();
    let g = grouped(&mut s, &[a, b]);
    let ties = ["Width", "Height"].map(|name| formula(&s, a, name));
    assert!(ties.iter().all(Option::is_some), "the group writes size ties: {ties:?}");
    let was = [number(&s, a, "Width"), number(&s, a, "Height")];
    mode(&mut s, a, "reposition");
    for (name, value) in ["Width", "Height"].into_iter().zip(was) {
        assert_eq!(formula(&s, a, name), None, "{name}: the tie is gone");
        near(number(&s, a, name), value, &format!("{name}: the number stays"));
    }
    assert!(formula(&s, a, "PinX").is_some_and(|f| f.starts_with(&format!("Sheet.{g}!"))), "the pin tie stays");
    let other = number(&s, b, "Width");
    double(&mut s, g);
    near(number(&s, a, "Width"), was[0], "a keeps its width");
    near(number(&s, b, "Width"), other * 2.0, "b is scaled");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(["Width", "Height"].map(|name| formula(&s, a, name)), ties, "undo gives the ties back");
}

/// A file's formulas stay until the person chooses: a member whose mode is 1 in the file grows by its tie, and choosing Reposition only for it, though that is what it reads, writes the numbers.
#[test]
fn choosing_reposition_only_for_a_member_that_already_reads_it_writes_the_numbers_over_its_size_ties() {
    let (mut s, a, b) = two_dropped();
    let g = grouped(&mut s, &[a, b]);
    set_number(&mut s, a, "ResizeMode", "1");
    let width = number(&s, a, "Width");
    double(&mut s, g);
    near(number(&s, a, "Width"), width * 2.0, "a file's tie goes on until the person chooses");
    let answer = run(&mut s, "shape.set_behavior", json!({"ids": [a], "in_group": "reposition"}));
    assert_eq!(answer["changed"], 1, "{answer}");
    assert_eq!(formula(&s, a, "Width"), None);
    double(&mut s, g);
    near(number(&s, a, "Width"), width * 2.0, "and now it keeps the size it has");
}

#[test]
fn a_formula_of_another_form_stays_when_reposition_only_is_chosen() {
    let (mut s, a, b) = two_dropped();
    let g = grouped(&mut s, &[a, b]);
    set_number(&mut s, a, "Width", &format!("GUARD(Sheet.{g}!Width*0.25)"));
    set_number(&mut s, a, "Height", &format!("Sheet.{g}!Height*0.5+0 in"));
    let before = ["Width", "Height"].map(|name| formula(&s, a, name));
    assert!(before.iter().all(Option::is_some), "{before:?}");
    mode(&mut s, a, "reposition");
    assert_eq!(["Width", "Height"].map(|name| formula(&s, a, name)), before);
}
