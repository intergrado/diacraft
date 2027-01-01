//! Where a layout writes the routing style. With the box ticked the whole page takes it and the connectors follow the page, those with a
//! style of their own keeping it; with the box cleared nothing of it is written.

use diacraft_doc::{CellAddr, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{EndGlue, PathStyle, connector_info, connector_style};
use serde_json::{Value, json};

use crate::draw::relayout::relayout::{join, page_cell, us_page};
use crate::draw::route::route_around::number_or_zero;
use crate::draw::route::route_settings::put_page;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, run, snapshot};

/// The two cells a connector holds of its own when the style is its own.
const OWN: [&str; 2] = ["ShapeRouteStyle", "ConLineRouteExt"];

/// Where the two ends of a connector are glued.
type Glued = [Option<EndGlue>; 2];

/// The three Process shapes A, B and C in a column, joined A to B, B to C and A to C, on a page whose `RouteStyle` is 6 and `LineRouteExt` 0. → the session, the shapes and the three
/// connectors in that order.
fn three() -> (Session, Vec<u32>, Vec<u32>) {
    let mut s = us_page(0.5);
    let shapes: Vec<u32> = [8.5, 6.0, 3.5].iter().map(|&y| drop_shape(&mut s, "process", 5.5, y)).collect();
    let wires: Vec<u32> = [(0, 1), (1, 2), (0, 2)].iter().map(|&(a, b)| join(&mut s, shapes[a], shapes[b])).collect();
    put_page(&mut s, "RouteStyle", "6");
    put_page(&mut s, "LineRouteExt", "0");
    (s, shapes, wires)
}

/// Re-Layout Page as V12 asks it: Flowchart, Top to Bottom, Spacing 0.5 in, and `more`.
fn lay_out(s: &mut Session, more: Value) {
    let mut params = json!({"style": "flowchart", "direction": "top_to_bottom", "spacing": 0.5});
    if let (Some(map), Some(more)) = (params.as_object_mut(), more.as_object()) {
        map.extend(more.clone());
    }
    run(s, "page.relayout", params);
}

fn right_angle(appearance: &str, apply: bool) -> Value {
    json!({"connector_style": "right_angle", "appearance": appearance, "apply_routing": apply})
}

/// The two cells of each connector, as they resolve.
fn own(s: &Session, wires: &[u32]) -> Vec<[f64; 2]> {
    wires.iter().map(|&w| OWN.map(|name| number_or_zero(doc(s), w, name))).collect()
}

fn page_route(s: &Session) -> (Option<f64>, Option<f64>) {
    (page_cell(doc(s), "RouteStyle"), page_cell(doc(s), "LineRouteExt"))
}

/// Lays out, checks that it is one step named Lay Out Shapes, and that one Undo gives back the drawing before, every cell of it.
fn one_step(s: &mut Session, more: Value, check: impl FnOnce(&Session)) {
    let before = snapshot(s);
    lay_out(s, more);
    assert_eq!(snapshot(s).undo_steps, before.undo_steps + 1, "one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Lay Out Shapes"));
    check(s);
    run(s, "edit.undo", json!({}));
    assert_eq!(snapshot(s).document, before.document, "one Undo gives back every cell");
}

#[test]
fn the_box_ticked_on_a_page_writes_the_page_cells_and_no_connector_cell() {
    let (mut s, _, wires) = three();
    one_step(&mut s, right_angle("straight", true), |s| {
        assert_eq!(page_route(s), (Some(1.0), Some(0.0)), "the page takes Right Angle, and LineRouteExt stays as it was");
        assert_eq!(own(s, &wires), vec![[0.0, 0.0]; 3], "no connector holds a style of its own");
        for &w in &wires {
            let facts = connector_style(doc(s), 1, w).unwrap();
            assert_eq!(facts.draws, PathStyle::RightAngle, "{w}");
        }
    });
}

#[test]
fn the_box_cleared_writes_neither_the_page_cells_nor_any_connector_cell() {
    let (mut s, _, wires) = three();
    let was = own(&s, &wires);
    one_step(&mut s, right_angle("straight", false), |s| {
        assert_eq!(page_route(s), (Some(6.0), Some(0.0)), "the page keeps its own style");
        assert_eq!(own(s, &wires), was, "the connectors as before");
    });
}

#[test]
fn curved_with_the_box_ticked_writes_line_route_ext_2_and_every_connector_is_drawn_curved() {
    let (mut s, _, wires) = three();
    one_step(&mut s, right_angle("curved", true), |s| {
        assert_eq!(page_route(s), (Some(1.0), Some(2.0)));
        assert_eq!(own(s, &wires), vec![[0.0, 0.0]; 3]);
        for &w in &wires {
            assert_eq!(connector_style(doc(s), 1, w).unwrap().draws, PathStyle::Curved, "{w}");
        }
    });
}

/// The connector from A to C set to Straight Lines (`ShapeRouteStyle` 16) with its own appearance Straight (`ConLineRouteExt` 1), as a Design tab choice leaves it.
fn with_straight_lines_of_its_own(s: &mut Session, wire: u32) {
    run(s, "connector.style", json!({"style": "straight", "ids": [wire]}));
    run(s, "sheet.set_cell", json!({"page": 1, "id": wire, "cell": "ShapeRouteStyle", "formula": "16"}));
    assert_eq!(own(s, &[wire]), vec![[16.0, 1.0]], "the connector holds a style of its own");
}

#[test]
fn a_connectors_own_straight_lines_and_appearance_survive_the_layout_with_the_box_ticked_or_cleared() {
    for apply in [true, false] {
        for appearance in ["straight", "curved"] {
            let (mut s, _, wires) = three();
            with_straight_lines_of_its_own(&mut s, wires[2]);
            one_step(&mut s, right_angle(appearance, apply), |s| {
                assert_eq!(own(s, &wires), vec![[0.0, 0.0], [0.0, 0.0], [16.0, 1.0]], "box {apply}, {appearance}: the connector keeps its own cells");
                assert_eq!(
                    connector_style(doc(s), 1, wires[2]).unwrap().draws,
                    PathStyle::CentreToCentre,
                    "box {apply}, {appearance}: still drawn straight"
                );
                let page = if apply { (Some(1.0), Some(if appearance == "curved" { 2.0 } else { 0.0 })) } else { (Some(6.0), Some(0.0)) };
                assert_eq!(page_route(s), page, "box {apply}, {appearance}: the page's cells");
            });
        }
    }
}

#[test]
fn the_box_ticked_on_a_selection_writes_the_selected_connectors_and_leaves_the_page_cells() {
    let (mut s, shapes, wires) = three();
    with_straight_lines_of_its_own(&mut s, wires[2]);
    let params = json!({
        "connector_style": "straight",
        "appearance": "straight",
        "apply_routing": true,
        "ids": [shapes[0], shapes[1], wires[0]],
    });
    one_step(&mut s, params, |s| {
        assert_eq!(
            own(s, &wires),
            vec![[2.0, 1.0], [0.0, 0.0], [16.0, 1.0]],
            "the selected connector takes the style and appearance; the others keep theirs"
        );
        assert_eq!(page_route(s), (Some(6.0), Some(0.0)), "the page's cells stay as they were");
    });
}

#[test]
fn a_selection_of_the_shapes_without_the_connector_named_routes_the_connector_between_them_and_keeps_its_style() {
    let (mut s, shapes, wires) = three();
    let params = json!({
        "connector_style": "straight",
        "appearance": "straight",
        "apply_routing": true,
        "ids": [shapes[0], shapes[1]],
    });
    let before = own(&s, &wires);
    one_step(&mut s, params, |s| {
        assert_eq!(own(s, &wires), before, "no connector is selected: none takes the style");
        assert_eq!(page_route(s), (Some(6.0), Some(0.0)), "the page's cells stay as they were");
    });
}

#[test]
fn a_selection_of_a_connector_alone_gives_it_the_cells() {
    let (mut s, _, wires) = three();
    one_step(
        &mut s,
        json!({
            "connector_style": "straight",
            "appearance": "straight",
            "apply_routing": true,
            "ids": [wires[2]],
        }),
        |s| {
            assert_eq!(own(s, &wires), vec![[0.0, 0.0], [0.0, 0.0], [2.0, 1.0]]);
            assert_eq!(page_route(s), (Some(6.0), Some(0.0)), "the page's cells stay as they were");
        },
    );
}

#[test]
fn straight_writes_line_route_ext_1_only_where_the_page_reads_another() {
    let (mut s, _, wires) = three();
    put_page(&mut s, "LineRouteExt", "2");
    lay_out(&mut s, json!({"connector_style": "straight", "appearance": "straight", "apply_routing": true}));
    assert_eq!(page_route(&s), (Some(2.0), Some(1.0)), "the page read Curved, so Straight is written");
    assert_eq!(own(&s, &wires), vec![[0.0, 0.0]; 3], "and no connector holds a cell of its own");
}

/// Shape A and shape B beside it, joined from the far side of each, the connector protected as `locks` says, then laid out left to right: from where the layout would not have glued it. → where its ends were glued, and are.
fn laid_out(locks: Value) -> (Glued, Glued) {
    let mut s = blank_session();
    let (a, b) = (drop_shape(&mut s, "rectangle", 2.0, 4.0), drop_shape(&mut s, "rectangle", 8.0, 4.0));
    let wire = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    if locks != json!({}) {
        run(&mut s, "shape.protect", json!({"ids": [wire], "locks": locks}));
    }
    let glued = |s: &Session| {
        let info = connector_info(doc(s), 1, wire);
        [info.begin, info.end]
    };
    let before = glued(&s);
    run(&mut s, "page.relayout", json!({"style": "flowchart", "direction": "left_to_right"}));
    (before, glued(&s))
}

#[test]
fn a_layout_glues_no_end_again_protected_or_not() {
    for locks in [json!({}), json!({"begin": true}), json!({"end": true}), json!({"begin": true, "end": true})] {
        let (drawn, after) = laid_out(locks.clone());
        assert_eq!(after, drawn, "{locks}");
    }
}

/// Takes the average shape size off page 1.
fn take_block(s: &mut Session) {
    s.edit("test", |d| {
        let mut sheet = d.counted_mut(&SheetRef::Page(1)).unwrap();
        for name in ["BlockSizeX", "BlockSizeY"] {
            sheet.remove_cell(&CellAddr::direct(name));
        }
        Ok(())
    })
    .unwrap();
}

/// The average shape size of a page that holds none is a length on paper, at every scale: 5 mm on a metric page and 0.25 in on another. A new page that holds the usual one says the same,
/// and a page that holds another says its own.
#[test]
fn the_layout_answers_the_usual_shape_size_of_the_pages_units_at_every_scale() {
    for (units, drawing_unit, size) in [("metric", "mm", 5.0 / 25.4), ("us", "in", 0.25)] {
        for scale in [1, 50] {
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({"units": units}));
            run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": drawing_unit, "drawing": scale, "drawing_unit": drawing_unit}));
            let what = format!("{units}, 1 to {scale}");
            assert_block(&format!("{what}, a new page"), &mut s, (size, size));
            take_block(&mut s);
            assert_eq!(page_cell(doc(&s), "BlockSizeX"), None, "{what}: no sheet holds one");
            assert_block(&what, &mut s, (size, size));
            run(&mut s, "page.set_routing", json!({"shape_size": {"x": 0.5, "y": 0.75}}));
            assert_block(&format!("{what}, its own"), &mut s, (0.5, 0.75));
        }
    }
}

/// Asserts that the layout of the page answers `want`, in inches on paper, for the size of its shapes.
#[track_caller]
fn assert_block(what: &str, s: &mut Session, want: (f64, f64)) {
    let block = run(s, "page.layout", json!({}))["block"].clone();
    let got = [&block["x"], &block["y"]].map(|side| side.as_f64().unwrap());
    assert!((got[0] - want.0).abs() < 1.0e-9 && (got[1] - want.1).abs() < 1.0e-9, "{what}: {got:?}, want {want:?}");
}
