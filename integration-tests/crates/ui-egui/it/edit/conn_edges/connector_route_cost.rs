//! The route of a routed connector is read when the window asks the place on that one connector, never for the scene or for every frame that the pointer rests on it.

use diacraft_testkit::package::{cell, shape};
use serde_json::json;

use crate::edit::text::editing::{at, edit_window_on};
use crate::files::fixture::{page_with, placed, write};
use crate::support::{Rest, TempDir, Window, button, move_to, run_command};

fn open_path() -> String {
    let rows: String = [("MoveTo", "0", "0", 1_u32), ("LineTo", "0.5", "0", 2_u32)]
        .iter()
        .map(|(kind, x, y, ix)| {
            let cells = [cell("X", x), cell("Y", y)].concat();
            format!(r#"<Row T="{kind}" IX="{ix}">{cells}</Row>"#)
        })
        .collect();
    let flags = [cell("NoFill", "1"), cell("NoLine", "0"), cell("NoShow", "0")].concat();
    format!(r#"<Section N="Geometry" IX="0">{flags}{rows}</Section>"#)
}

fn routed_connector(id: u32, x: f64, y: f64) -> String {
    let ends = [
        cell("ObjType", "2"),
        cell("BeginX", &x.to_string()),
        cell("BeginY", &y.to_string()),
        cell("EndX", &(x + 0.5).to_string()),
        cell("EndY", &y.to_string()),
    ]
    .concat();
    let marker = r#"<Section N="User"><Row N="DiaCraftRoute"><Cell N="Value" V="1"/></Row></Section>"#;
    shape(id, &[placed(x, y, 0.5, 0.0), ends, marker.to_owned(), open_path()].concat())
}

fn page_of_routed_connectors() -> String {
    (0..200_u32)
        .map(|i| {
            let (col, row) = (i % 10, i / 10);
            routed_connector(i + 1, 1.0 + f64::from(col), 0.5 + 0.35 * f64::from(row))
        })
        .collect()
}

fn window_on_routed_page(dir: &TempDir) -> Window {
    let file = write(dir.path(), "routed-connectors.vsdx", &page_with(&page_of_routed_connectors()));
    let mut session = diacraft_engine::Session::new();
    session.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    run_command(&mut w, "view.fitPage", json!({}));
    w.rest();
    w
}

#[test]
fn no_route_is_read_for_a_page_of_routed_connectors_and_one_for_the_connector_asked() {
    let dir = TempDir::new("route-cost");
    let mut w = window_on_routed_page(&dir);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    w.rest();
    let end = w.state().connector_end_point(1, true).expect("the first connector has an end handle");
    for _ in 0..3 {
        move_to(&mut w, end);
    }
    button(&mut w, end, true);
    let blank = at(&w, 0.4, 8.0);
    let target = at(&w, 2.25, 0.52);
    diacraft_ui_egui::work::reset();
    for _ in 0..10 {
        move_to(&mut w, blank);
    }
    assert_eq!(
        diacraft_ui_egui::work::work().connector_routes_read,
        0,
        "no route is read for the scene or over blank page: {:?}",
        diacraft_ui_egui::work::work()
    );
    for _ in 0..10 {
        move_to(&mut w, target);
    }
    let preview = w.state().drag_preview().expect("the drag is on");
    assert_eq!(preview.end_on, Some(2), "the pointer rests on the second connector");
    assert_eq!(
        diacraft_ui_egui::work::work().connector_routes_read,
        1,
        "the route of the connector is read once for ten frames: {:?}",
        diacraft_ui_egui::work::work()
    );
    assert_eq!(w.state().ui_panics(), 0);
    button(&mut w, target, false);
    w.rest();
}
