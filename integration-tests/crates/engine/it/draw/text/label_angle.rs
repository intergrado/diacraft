//! A text angle a person writes in `TxtAngle` of a connector, in the ShapeSheet or by `sheet.set_cell`, stays with the connector (
//! `docs/commands/connectors.md` "The label"). The angle is one in the connector's own frame, and a route keeps it whatever turns the frame.

use diacraft_doc::{CellAddr, Document, Lookup, Owner, RowKey};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, check_session, run};

/// The angle the tests type, in degrees.
const TYPED: f64 = 30.0;

/// The styles a connector can have, and none for the right-angle one it starts with.
const STYLES: [Option<&str>; 3] = [None, Some("straight"), Some("curved")];

fn sheet_of(d: &Document, id: u32) -> &diacraft_doc::Sheet {
    &d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet
}

/// What shape `id` holds in `cell`: its value as a number.
fn number(d: &Document, id: u32, cell: &str) -> f64 {
    match sheet_of(d, id).lookup(&CellAddr::direct(cell)) {
        Lookup::Found(cell) => cell.value.as_ref().and_then(|v| v.number()).unwrap_or(0.0),
        _ => 0.0,
    }
}

/// Whether connector `id` holds the row that records an angle a person gave.
fn recorded(d: &Document, id: u32) -> bool {
    let row = CellAddr::in_row("User", None, RowKey::name("DiaCraftTextLocalAngle"), "Value");
    matches!(sheet_of(d, id).lookup(&row), Lookup::Found(_))
}

/// The angle of the label of connector `id` in its own frame, in degrees, and on the page.
fn angles(s: &mut Session, id: u32) -> (f64, f64) {
    let r = run(s, "text.block", json!({"id": id}));
    (r["angle"].as_f64().unwrap(), r["direction"].as_f64().unwrap())
}

fn same_direction(a: f64, b: f64) -> bool {
    let d = (a - b).rem_euclid(360.0);
    d < 1.0e-6 || 360.0 - d < 1.0e-6
}

#[track_caller]
fn assert_typed(s: &mut Session, id: u32, what: &str) {
    let (own, page) = angles(s, id);
    assert!(same_direction(own, TYPED), "{what}: the label's own angle is {own}");
    let frame = number(doc(s), id, "Angle").to_degrees();
    assert!(same_direction(page, frame + TYPED) || same_direction(page, frame - TYPED), "{what}: on the page it is {page}, the frame {frame}");
    assert!(recorded(doc(s), id), "{what}: the angle is not recorded");
}

/// An upright label: the page direction is level and no angle is recorded.
#[track_caller]
fn assert_upright(s: &mut Session, id: u32, what: &str) {
    let (own, page) = angles(s, id);
    assert!(same_direction(page, 0.0), "{what}: on the page it is {page}, its own angle {own}");
    assert!(!recorded(doc(s), id), "{what}: an angle is recorded");
}

/// Boxes A at (3, 4) and B at (9, 6), joined from A's top point to B's left point by a connector of `style`, with text when `text`. → (session, A, connector)
fn joined(style: Option<&str>, text: bool) -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 3.0, 4.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 9.0, 6.0);
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 0}, "to": {"id": b, "point": 1}})));
    if text {
        run(&mut s, "shape.set_text", json!({"id": c, "text": "Label"}));
    }
    if let Some(style) = style {
        run(&mut s, "connector.style", json!({"ids": [c], "style": style}));
    }
    (s, a, c)
}

fn set_angle(s: &mut Session, c: u32, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": c, "cell": "TxtAngle", "formula": formula}));
}

fn move_by(s: &mut Session, id: u32, dx: f64, dy: f64) {
    run(s, "shape.move", json!({"ids": [id], "dx": dx, "dy": dy}));
}

#[test]
fn a_typed_angle_stays_through_a_move_and_through_undo_and_redo() {
    for style in STYLES {
        let (mut s, a, c) = joined(style, true);
        let before = angles(&mut s, c);
        set_angle(&mut s, c, "30 deg");
        assert_typed(&mut s, c, &format!("{style:?}: typed"));
        move_by(&mut s, a, -0.5, 1.5);
        assert_typed(&mut s, c, &format!("{style:?}: moved"));
        run(&mut s, "edit.undo", json!({}));
        assert_typed(&mut s, c, &format!("{style:?}: the move undone"));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(angles(&mut s, c), before, "{style:?}: the angle undone");
        assert!(!recorded(doc(&s), c), "{style:?}");
        run(&mut s, "edit.redo", json!({}));
        run(&mut s, "edit.redo", json!({}));
        assert_typed(&mut s, c, &format!("{style:?}: redone"));
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_typed_angle_of_a_connector_with_no_text_yet_is_kept_for_the_text() {
    for style in STYLES {
        let (mut s, a, c) = joined(style, false);
        set_angle(&mut s, c, "30 deg");
        run(&mut s, "shape.set_text", json!({"id": c, "text": "Later"}));
        move_by(&mut s, a, -0.5, 1.5);
        assert_typed(&mut s, c, &format!("{style:?}"));
    }
}

#[test]
fn an_angle_set_in_one_batch_with_the_move_of_a_shape_stays() {
    for style in STYLES {
        let (mut s, a, c) = joined(style, true);
        run(
            &mut s,
            "sheet.set_cells",
            json!({"writes": [
                {"id": c, "cell": "TxtAngle", "formula": "30 deg"},
                {"id": a, "cell": "PinY", "formula": "5.5 in"},
            ]}),
        );
        assert_typed(&mut s, c, &format!("{style:?}: the batch"));
        move_by(&mut s, a, -0.5, -1.0);
        assert_typed(&mut s, c, &format!("{style:?}: moved"));
    }
}

#[test]
fn writing_the_default_back_leaves_the_label_upright_again() {
    for style in STYLES {
        for reset in ["0 deg", ""] {
            let (mut s, a, c) = joined(style, true);
            set_angle(&mut s, c, "30 deg");
            move_by(&mut s, a, -0.5, 1.5);
            assert_typed(&mut s, c, &format!("{style:?} {reset:?}: typed"));
            set_angle(&mut s, c, reset);
            assert!(!recorded(doc(&s), c), "{style:?} {reset:?}: the record stays");
            move_by(&mut s, a, 0.5, -1.0);
            assert_upright(&mut s, c, &format!("{style:?} {reset:?}: moved"));
            assert_eq!(check_session(&s), Ok(()));
        }
    }
}

#[test]
fn a_connector_nobody_touched_holds_the_same_cells_after_ten_moves() {
    for style in STYLES {
        let (mut s, a, c) = joined(style, true);
        let mut held = Vec::new();
        for n in 0..10 {
            let dy = if n % 2 == 0 { 1.5 } else { -1.5 };
            move_by(&mut s, a, 0.0, dy);
            assert_upright(&mut s, c, &format!("{style:?}: move {n}"));
            if n % 2 == 1 {
                held.push(format!("{:?}", sheet_of(doc(&s), c)));
            }
        }
        assert!(held.windows(2).all(|w| w[0] == w[1]), "{style:?}: the cells change: {held:?}");
    }
}

/// A connector glued to another is routed after it, and more than once in a command when both are: what the route writes is no angle of a person's.
#[test]
fn a_route_made_twice_in_one_command_records_no_angle() {
    for style in ["straight", "right-angle"] {
        let mut s = blank_session();
        let a = drop_shape(&mut s, "legacy.rectangle", 2.0, 6.0);
        let b = drop_shape(&mut s, "legacy.rectangle", 8.0, 6.0);
        let d = drop_shape(&mut s, "legacy.rectangle", 3.0, 2.0);
        let c1 = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
        let c2 = id_of(&run(&mut s, "connector.add", json!({"from": {"id": d}, "to": {"id": c1, "x": 4.0, "y": 6.0}})));
        for c in [c1, c2] {
            run(&mut s, "shape.set_text", json!({"id": c, "text": "Label"}));
        }
        run(&mut s, "connector.style", json!({"ids": [c1, c2], "style": style}));
        for (dx, dy) in [(0.0, 1.0), (1.5, -2.0), (-2.0, 0.5)] {
            move_by(&mut s, a, dx, dy);
            assert_upright(&mut s, c1, &format!("{style}: first connector"));
            assert_upright(&mut s, c2, &format!("{style}: second connector"));
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_typed_angle_is_kept_after_a_save_and_a_reopen() {
    for file in ["a.diacraft", "a.vsdx", "a.odg"] {
        for style in STYLES {
            let dir = Dir::new();
            let path = dir.path(file);
            let (mut s, a, c) = joined(style, true);
            set_angle(&mut s, c, "30 deg");
            run(&mut s, "file.save_as", json!({"path": path}));
            run(&mut s, "file.open", json!({"path": path}));
            move_by(&mut s, a, -0.5, 1.5);
            assert_typed(&mut s, c, &format!("{file} {style:?}"));
        }
    }
}

/// A connector of a draw.io file keeps the angle its text has, as before: it holds an imported anchor, and no record is made of it.
#[test]
fn an_imported_drawio_connector_keeps_a_typed_angle_as_before() {
    let dir = Dir::new();
    let path = dir.path("a.drawio");
    let vertex = |id: &str, x: u32| {
        format!(
            r#"<mxCell id="{id}" value="" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="{x}" y="200" width="120" height="60" as="geometry"/></mxCell>"#
        )
    };
    let edge = r#"<mxCell id="e" value="yes" style="edgeStyle=orthogonalEdgeStyle;" edge="1" parent="1" source="a" target="b"><mxGeometry relative="1" as="geometry"/></mxCell>"#;
    let model = format!(
        r#"<mxGraphModel pageWidth="850" pageHeight="1100"><root><mxCell id="0"/><mxCell id="1" parent="0"/>{}{}{edge}</root></mxGraphModel>"#,
        vertex("a", 100),
        vertex("b", 500)
    );
    std::fs::write(&path, model).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let shapes = &doc(&s).page(1).unwrap().shapes;
    let c = shapes.iter().find(|shape| shape.sheet.cell("BeginX").is_some()).unwrap().id;
    let a = shapes.iter().find(|shape| shape.sheet.cell("BeginX").is_none()).unwrap().id;
    set_angle(&mut s, c, "30 deg");
    move_by(&mut s, a, 0.0, 1.5);
    let (own, _) = angles(&mut s, c);
    assert!(same_direction(own, TYPED), "{own}");
    assert!(!recorded(doc(&s), c));
}
