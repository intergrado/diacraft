//! The end of a connector or a line let go on the edge of a shape is glued there while Glue to Shape geometry is ticked: the mark shows before the
//! release, and a new drawing has the box clear. The drawing is boxes of a file with no `Connection` section, 2 by 1 inches, their lower left corners at (2, 6), (7, 6) and (7, 2).

use diacraft_doc::{Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::snap::OPTIONS;
use egui::Modifiers;
use serde_json::{Map, Value, json};

use crate::edit::guides::guides::press_and_drag;
use crate::edit::text::editing::{at, drag_with, shape_ids};
use crate::support::{Rest, TempDir, Window, button, run_command};

/// The upper left box, which the ends go to: from (2, 6) to (4, 7).
const BOX: u32 = 1;

fn boxes_window(dir: &TempDir, ticked: bool) -> Window {
    let shapes = [(1, 2.0, 6.0), (2, 7.0, 6.0), (3, 7.0, 2.0)].map(|(id, x, y)| crate::files::fixture::boxed(id, x, y, 2.0, 1.0)).concat();
    let path = crate::files::fixture::write(dir.path(), "edges.vsdx", &crate::files::fixture::page_with(&shapes));
    let mut session = diacraft_engine::Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = crate::support::fast_window(
        diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer()),
        [1280.0, 900.0],
    );
    w.rest();
    run_command(&mut w, "view.fitPage", json!({}));
    run_command(&mut w, "snap.set", json!({"glue": true, "glue_connection_points": true, "glue_geometry": ticked}));
    w.rest();
    w
}

fn choose(w: &mut Window, tool: &str) {
    run_command(w, tool, json!({}));
    w.rest();
}

/// What the end `cell` (`BeginX` or `EndX`) of shape `id` is glued to: the shape and the `ToPart`, 3 for the whole of it and 100 plus the number of a connection point.
fn glued(w: &Window, id: u32, cell: &str) -> Option<(u32, u32)> {
    let page = w.state().session().document().unwrap().pages.get(0).unwrap();
    page.connects.iter().find(|c| c.from_sheet == id && c.from_cell.as_deref() == Some(cell)).map(|c| (c.to_sheet, c.to_part.unwrap_or(0)))
}

/// The formulas of `X` and `Y` of each connection point of the box, in row order.
fn points(w: &Window) -> Vec<(String, String)> {
    let doc = w.state().session().document().unwrap();
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), BOX).unwrap();
    let rows = Resolver::new(doc).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Connection", None)).unwrap_or_default();
    rows.iter()
        .map(|row| {
            let said = |name: &str| {
                let found = row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, found)| found.value.cell);
                found.and_then(|cell| cell.formula.text()).unwrap_or("no formula").to_owned()
            };
            (said("X"), said("Y"))
        })
        .collect()
}

/// Whether a place is at a share of the top of the box, as far as the window's points on the screen let a pointer say.
#[track_caller]
fn assert_on_top(point: &(String, String), share: f64) {
    let x: f64 = point.0.strip_prefix("Width*").unwrap_or_else(|| panic!("{point:?}")).parse().unwrap();
    assert!((x - share).abs() < 0.01 && point.1 == "Height*1", "{point:?} is not {share} along the top");
}

fn last_shape(w: &Window) -> u32 {
    *shape_ids(w).last().unwrap()
}

#[test]
fn the_connector_tool_let_go_on_an_edge_glues_there_and_the_mark_shows_before_the_release() {
    let dir = TempDir::new("edge-tool");
    let mut w = boxes_window(&dir, true);
    choose(&mut w, "tool.connector");
    let (from, to) = (at(&w, 8.0, 2.5), at(&w, 2.5, 7.04));
    press_and_drag(&mut w, from, to);
    let preview = w.state().drag_preview().expect("the drag is on");
    let end = preview.end.expect("the end is shown");
    assert!((end.0 - 2.5).abs() < 0.01 && (end.1 - 7.0).abs() < 1.0e-6, "the end is drawn on the edge: {end:?}");
    assert_eq!((preview.end_on, preview.end_glued), (Some(BOX), None), "on the box, at no connection point of it yet");
    diacraft_ui_egui::work::reset();
    w.step();
    assert!(diacraft_ui_egui::work::work().points_marked >= 1, "the green mark is painted at the place");
    button(&mut w, to, false);
    w.rest();
    let made = last_shape(&w);
    assert_eq!(glued(&w, made, "EndX"), Some((BOX, 100)));
    assert_eq!(glued(&w, made, "BeginX"), Some((3, 3)), "the begin, in the middle of a box, is on the whole of it");
    let held = points(&w);
    assert_eq!(held.len(), 1);
    assert_on_top(&held[0], 0.25);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn an_end_let_go_just_inside_the_edge_is_on_it_and_one_in_the_middle_is_on_the_whole_shape() {
    let dir = TempDir::new("edge-inside");
    let mut w = boxes_window(&dir, true);
    choose(&mut w, "tool.connector");
    drag_with(&mut w, (8.0, 2.5), (3.5, 6.95), Modifiers::NONE);
    let on_edge = last_shape(&w);
    assert_eq!(glued(&w, on_edge, "EndX"), Some((BOX, 100)));
    assert_on_top(&points(&w)[0], 0.75);
    drag_with(&mut w, (8.0, 2.5), (3.0, 6.5), Modifiers::NONE);
    assert_eq!(glued(&w, last_shape(&w), "EndX"), Some((BOX, 3)));
    // From the edge to elsewhere: the begin is glued to it, to the point that is there.
    drag_with(&mut w, (3.5, 7.0), (5.5, 4.0), Modifiers::NONE);
    assert_eq!(glued(&w, last_shape(&w), "BeginX"), Some((BOX, 100)));
    assert_eq!(points(&w).len(), 1, "two ends at one place hold one point");
}

#[test]
fn with_the_box_clear_an_end_on_an_edge_makes_no_point() {
    let dir = TempDir::new("edge-clear");
    let mut w = boxes_window(&dir, false);
    choose(&mut w, "tool.connector");
    drag_with(&mut w, (8.0, 2.5), (2.5, 6.97), Modifiers::NONE);
    assert_eq!(glued(&w, last_shape(&w), "EndX"), Some((BOX, 3)), "the connector is on the whole shape");
    choose(&mut w, "tool.line");
    drag_with(&mut w, (5.0, 4.0), (2.5, 7.0), Modifiers::NONE);
    assert_eq!(glued(&w, last_shape(&w), "EndX"), None, "and a drawn line is free");
    assert_eq!(points(&w), []);
}

#[test]
fn an_end_dragged_onto_an_edge_and_off_again_brings_its_point_and_takes_it() {
    let dir = TempDir::new("edge-drag");
    let mut w = boxes_window(&dir, true);
    for tool in ["tool.connector", "tool.line"] {
        choose(&mut w, tool);
        drag_with(&mut w, (5.0, 3.0), (6.0, 4.5), Modifiers::NONE);
        let line = last_shape(&w);
        choose(&mut w, "tool.pointer");
        run_command(&mut w, "edit.select", json!({"ids": [line]}));
        w.rest();
        for (to, held) in [((2.5, 7.03), 1), ((3.5, 7.03), 1), ((5.5, 5.0), 0)] {
            let handle = w.state().connector_end_point(line, true).expect("an end handle");
            let from = w.state().page_point_at(handle).unwrap();
            drag_with(&mut w, from, to, Modifiers::NONE);
            assert_eq!(points(&w).len(), held, "{tool} let go at {to:?}: {:?}", points(&w));
            assert_eq!(glued(&w, line, "EndX"), (held == 1).then_some((BOX, 100)), "{tool} let go at {to:?}");
        }
        // The next one is let go at the same places, and would be glued to this one there.
        run_command(&mut w, "shape.delete", json!({"ids": [line]}));
        w.rest();
    }
}

#[test]
fn a_line_drawn_from_an_edge_onto_an_edge_is_glued_at_both_ends_with_alt_too() {
    let dir = TempDir::new("edge-line");
    for modifiers in [Modifiers::NONE, Modifiers::ALT] {
        let mut w = boxes_window(&dir, true);
        choose(&mut w, "tool.line");
        drag_with(&mut w, (2.5, 7.0), (8.0, 3.0), modifiers);
        let line = last_shape(&w);
        assert_eq!((glued(&w, line, "BeginX"), glued(&w, line, "EndX")), (Some((BOX, 100)), Some((3, 100))), "{modifiers:?}");
        assert_on_top(&points(&w)[0], 0.25);
        run_command(&mut w, "edit.undo", json!({}));
        assert_eq!((shape_ids(&w).len(), points(&w).len()), (3, 0), "one step takes the line and its points");
    }
}

#[test]
fn with_glue_to_connection_points_clear_the_edge_still_takes_an_end_and_the_middle_takes_none() {
    let dir = TempDir::new("edge-alone");
    let mut w = boxes_window(&dir, true);
    run_command(&mut w, "snap.set", json!({"glue_connection_points": false}));
    choose(&mut w, "tool.connector");
    drag_with(&mut w, (5.0, 3.0), (2.5, 7.0), Modifiers::NONE);
    assert_eq!(glued(&w, last_shape(&w), "EndX"), Some((BOX, 100)));
    drag_with(&mut w, (5.0, 3.0), (3.0, 6.5), Modifiers::NONE);
    assert_eq!(glued(&w, last_shape(&w), "EndX"), None);
    run_command(&mut w, "snap.set", json!({"glue": false}));
    drag_with(&mut w, (5.0, 3.0), (3.5, 7.0), Modifiers::NONE);
    assert_eq!(glued(&w, last_shape(&w), "EndX"), None, "with the Glue switch off nothing glues");
    assert_eq!(points(&w).len(), 1);
}

#[test]
fn with_shape_vertices_ticked_a_lines_end_is_glued_to_a_corner() {
    let dir = TempDir::new("corner");
    let mut w = boxes_window(&dir, false);
    run_command(&mut w, "snap.set", json!({"glue_vertices": true}));
    let corner = [("Width*1".to_owned(), "Height*1".to_owned())];
    // Drawn onto the corner from outside the box, and from inside it, with Alt held too.
    for (to, modifiers) in [((4.03, 7.03), Modifiers::NONE), ((3.95, 6.95), Modifiers::NONE), ((4.0, 7.0), Modifiers::ALT)] {
        choose(&mut w, "tool.line");
        drag_with(&mut w, (5.5, 4.0), to, modifiers);
        assert_eq!((glued(&w, last_shape(&w), "EndX"), points(&w)), (Some((BOX, 100)), corner.to_vec()), "let go at {to:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert_eq!(points(&w), []);
    }
    // An end dragged there, from inside the box as well, and one let go in the middle of a side.
    drag_with(&mut w, (5.5, 4.0), (6.0, 5.0), Modifiers::NONE);
    let line = last_shape(&w);
    choose(&mut w, "tool.pointer");
    for (to, held) in [((4.03, 7.03), 1), ((3.95, 6.95), 1), ((3.0, 7.03), 0)] {
        run_command(&mut w, "edit.select", json!({"ids": [line]}));
        w.rest();
        let from = w.state().page_point_at(w.state().connector_end_point(line, true).expect("an end handle")).unwrap();
        drag_with(&mut w, from, to, Modifiers::NONE);
        assert_eq!(points(&w).len(), held, "let go at {to:?}: {:?}", points(&w));
    }
}

/// Every option of Snap & Glue off but Snap, Glue and `on`.
fn only(w: &mut Window, on: &[&str]) {
    let options: Map<String, Value> =
        OPTIONS.iter().map(|o| (o.name.to_owned(), json!(matches!(o.name, "snap" | "glue") || on.contains(&o.name)))).collect();
    run_command(w, "snap.set", Value::Object(options));
}

/// The tip says Glue where letting go glues, by the place on the edge (a corner, the middle of a side, elsewhere), and Snap where the end only takes the place. A connector's end
/// that takes the whole of the shape at a corner has none.
#[test]
fn the_tip_follows_the_glue_that_letting_go_makes() {
    let dir = TempDir::new("edge-tip");
    let mut w = boxes_window(&dir, true);
    let (edge, corner, point) = ((2.5, 7.04), (4.03, 7.03), Some((BOX, 100)));
    for (tool, on, to, words, held) in [
        ("tool.connector", "glue_geometry", edge, Some("Glue to Geometry"), point),
        ("tool.line", "glue_geometry", edge, Some("Glue to Geometry"), point),
        ("tool.line", "glue_geometry", corner, Some("Glue to Vertex"), point),
        ("tool.line", "glue_geometry", (3.0, 7.04), Some("Glue to Handle"), point),
        ("tool.line", "glue_vertices", corner, Some("Glue to Vertex"), point),
        ("tool.line", "glue_handles", (3.0, 7.04), Some("Glue to Handle"), point),
        ("tool.connector", "glue_handles", (3.0, 7.04), Some("Glue to Handle"), point),
        ("tool.line", "snap_geometry", edge, Some("Snap to Geometry"), None),
        ("tool.line", "snap_vertices", corner, Some("Snap to Vertex"), None),
        ("tool.line", "glue_handles", corner, None, None),
        ("tool.connector", "glue_geometry", corner, None, Some((BOX, 3))),
        ("tool.connector", "glue_handles", corner, None, Some((BOX, 3))),
        ("tool.connector", "glue_vertices", corner, Some("Glue to Vertex"), point),
    ] {
        only(&mut w, &[on]);
        choose(&mut w, tool);
        let (from, spot) = (at(&w, 5.5, 2.5), at(&w, to.0, to.1));
        press_and_drag(&mut w, from, spot);
        w.step();
        assert_eq!(w.state().window_state()["snapTip"], json!(words), "{tool} with {on} at {to:?}");
        button(&mut w, spot, false);
        w.rest();
        assert_eq!(glued(&w, last_shape(&w), "EndX"), held, "{tool} with {on} at {to:?}");
        run_command(&mut w, "edit.undo", json!({}));
    }
}

/// With Shape vertices clear the end of a connector on a corner takes the whole shape by any other box under Glue to, Connection points or not, and the whole shape is marked
/// while the end is held.
#[test]
fn a_connectors_end_on_a_corner_takes_the_whole_shape_with_any_box_but_shape_vertices() {
    let dir = TempDir::new("corner-whole");
    let mut w = boxes_window(&dir, true);
    for on in ["glue_guides", "glue_handles", "glue_connection_points", "glue_geometry"] {
        only(&mut w, &[on]);
        choose(&mut w, "tool.connector");
        // From inside the box and from outside it.
        for spot in [(3.97, 6.97), (4.03, 7.03)] {
            let (from, to) = (at(&w, 5.5, 2.5), at(&w, spot.0, spot.1));
            press_and_drag(&mut w, from, to);
            let preview = w.state().drag_preview().expect("the drag is on");
            assert_eq!(preview.end_glued, Some((BOX, None)), "{on} at {spot:?}: the whole shape is marked");
            button(&mut w, to, false);
            w.rest();
            assert_eq!((glued(&w, last_shape(&w), "EndX"), points(&w)), (Some((BOX, 3)), Vec::new()), "{on} at {spot:?}");
        }
    }
    // An end that is free is dragged there; away from the corners the whole shape needs Connection points.
    only(&mut w, &["glue_handles"]);
    drag_with(&mut w, (5.5, 2.5), (6.0, 4.5), Modifiers::NONE);
    let line = last_shape(&w);
    assert_eq!(glued(&w, line, "EndX"), None);
    choose(&mut w, "tool.pointer");
    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    w.rest();
    for (to, held) in [((3.98, 6.98), Some((BOX, 3))), ((3.0, 6.5), None)] {
        let from = w.state().page_point_at(w.state().connector_end_point(line, true).expect("an end handle")).unwrap();
        drag_with(&mut w, from, to, Modifiers::NONE);
        assert_eq!((glued(&w, line, "EndX"), points(&w)), (held, Vec::new()), "let go at {to:?}");
    }
}

/// With Shape vertices ticked, alone and with every other box, the end of a connector is glued to the corner as the end of a line is, from inside the shape and from outside it,
/// drawn there and dragged there.
#[test]
fn with_shape_vertices_ticked_a_connectors_end_is_glued_to_the_corner() {
    let dir = TempDir::new("corner-point");
    let mut w = boxes_window(&dir, true);
    let corner = [("Width*1".to_owned(), "Height*1".to_owned())];
    for on in [["glue_vertices"].as_slice(), &["glue_guides", "glue_handles", "glue_vertices", "glue_connection_points", "glue_geometry"]] {
        only(&mut w, on);
        for spot in [(3.95, 6.95), (4.05, 7.05)] {
            choose(&mut w, "tool.connector");
            let (from, to) = (at(&w, 5.5, 2.5), at(&w, spot.0, spot.1));
            press_and_drag(&mut w, from, to);
            let preview = w.state().drag_preview().expect("the drag is on");
            assert_eq!((preview.end_on, preview.end_glued), (Some(BOX), None), "{on:?} at {spot:?}: the place is marked, not the whole shape");
            button(&mut w, to, false);
            w.rest();
            assert_eq!((glued(&w, last_shape(&w), "EndX"), points(&w)), (Some((BOX, 100)), corner.to_vec()), "{on:?} at {spot:?}");
            run_command(&mut w, "edit.undo", json!({}));
        }
    }
    drag_with(&mut w, (5.5, 2.5), (6.0, 4.5), Modifiers::NONE);
    let line = last_shape(&w);
    choose(&mut w, "tool.pointer");
    run_command(&mut w, "edit.select", json!({"ids": [line]}));
    w.rest();
    let from = w.state().page_point_at(w.state().connector_end_point(line, true).expect("an end handle")).unwrap();
    drag_with(&mut w, from, (3.95, 6.95), Modifiers::NONE);
    assert_eq!((glued(&w, line, "EndX"), points(&w)), (Some((BOX, 100)), corner.to_vec()));
}

/// With Shape handles alone ticked the end of a line is glued to the middle handle of a side, drawn there or dragged there, with Alt held too, and on a corner handle it is free.
#[test]
fn with_shape_handles_ticked_a_lines_end_is_glued_to_the_middle_of_a_side() {
    let dir = TempDir::new("handle");
    let mut w = boxes_window(&dir, true);
    only(&mut w, &["glue_handles"]);
    let middle = [("Width*1".to_owned(), "Height*0.5".to_owned())];
    for (to, modifiers) in [((4.03, 6.53), Modifiers::NONE), ((3.97, 6.47), Modifiers::NONE), ((4.0, 6.5), Modifiers::ALT)] {
        choose(&mut w, "tool.line");
        drag_with(&mut w, (5.5, 4.0), to, modifiers);
        assert_eq!((glued(&w, last_shape(&w), "EndX"), points(&w)), (Some((BOX, 100)), middle.to_vec()), "let go at {to:?}");
        run_command(&mut w, "edit.undo", json!({}));
        assert_eq!(points(&w), []);
    }
    drag_with(&mut w, (5.5, 4.0), (6.0, 5.0), Modifiers::NONE);
    let line = last_shape(&w);
    choose(&mut w, "tool.pointer");
    for (to, held) in [((3.97, 6.53), 1), ((4.03, 7.03), 0), ((3.5, 6.97), 0)] {
        run_command(&mut w, "edit.select", json!({"ids": [line]}));
        w.rest();
        let from = w.state().page_point_at(w.state().connector_end_point(line, true).expect("an end handle")).unwrap();
        drag_with(&mut w, from, to, Modifiers::NONE);
        assert_eq!((points(&w).len(), glued(&w, line, "EndX")), (held, (held == 1).then_some((BOX, 100))), "let go at {to:?}: {:?}", points(&w));
    }
}

/// An end let go eight pixels inside the edge is on it, at 100 and at 200 %, with Shape geometry alone and with Connection points.
#[test]
fn an_end_eight_pixels_inside_the_edge_is_on_it_at_any_zoom() {
    let dir = TempDir::new("edge-inside-8");
    let mut w = boxes_window(&dir, true);
    for percent in [100, 200] {
        let about = at(&w, 3.0, 6.5);
        run_command(&mut w, "view.zoom", json!({"percent": percent, "x": about.x, "y": about.y}));
        w.rest();
        for on in [["glue_geometry"].as_slice(), &["glue_geometry", "glue_connection_points"]] {
            only(&mut w, on);
            choose(&mut w, "tool.connector");
            let (from, edge) = (at(&w, 4.6, 5.6), at(&w, 2.5, 7.0));
            let to = edge + egui::vec2(0.0, 8.0);
            press_and_drag(&mut w, from, to);
            button(&mut w, to, false);
            w.rest();
            assert_eq!(glued(&w, last_shape(&w), "EndX"), Some((BOX, 100)), "{percent} %, {on:?}");
            assert_on_top(&points(&w)[0], 0.25);
            run_command(&mut w, "edit.undo", json!({}));
        }
    }
}

/// An end that an edge takes, glued to it or snapped onto it, keeps its place, and one that nothing takes there goes onto the level direction from the start.
#[test]
fn the_drawing_aids_pull_no_end_off_the_edge_it_is_glued_to() {
    let dir = TempDir::new("edge-aids");
    let mut w = boxes_window(&dir, true);
    for (on, aid) in [(Some("glue_geometry"), Value::Null), (Some("snap_geometry"), Value::Null), (None, json!(180))] {
        only(&mut w, on.as_slice());
        choose(&mut w, "tool.line");
        // A quarter of the way up the right side of the box, and 0.05 inch below the level of the start.
        let (from, to) = (at(&w, 5.5, 6.3), at(&w, 4.03, 6.25));
        press_and_drag(&mut w, from, to);
        w.step();
        assert_eq!(w.state().window_state()["drawing"]["aid"], aid, "{on:?}");
        button(&mut w, to, false);
        w.rest();
        let held = points(&w);
        let takes = on == Some("glue_geometry");
        assert_eq!((held.len(), glued(&w, last_shape(&w), "EndX")), if takes { (1, Some((BOX, 100))) } else { (0, None) }, "{on:?}");
        if let [(x, y)] = held.as_slice() {
            let share: f64 = y.strip_prefix("Height*").unwrap().parse().unwrap();
            assert!(x == "Width*1" && (share - 0.25).abs() < 0.01, "({x}, {y}) is a quarter of the way up the right side");
        }
        run_command(&mut w, "edit.undo", json!({}));
    }
}
