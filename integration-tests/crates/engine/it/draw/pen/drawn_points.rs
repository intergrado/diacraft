//! A drawn rectangle or ellipse holds no connection point, so a connector added to it glues to the whole of the shape.

use diacraft_engine::Session;
use diacraft_engine::draw::connection_points;
use serde_json::{Value, json};

use crate::draw::connect::connectors::connect_whole::{glue_rows, id_of};
use crate::draw::pen::draw_tools::shape_of;
use crate::draw::shapes::edit::doc;
use crate::{check_session, run};

/// A session on a new blank drawing in `units`, `us` or `metric`.
fn new_drawing(units: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    s
}

fn draw(s: &mut Session, tool: &str, points: Value) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points})))
}

#[test]
fn a_drawn_rectangle_and_ellipse_hold_no_connection_points() {
    for units in ["us", "metric"] {
        let mut s = new_drawing(units);
        let rectangle = draw(&mut s, "rectangle", json!([[1, 2], [3, 3]]));
        let ellipse = draw(&mut s, "ellipse", json!([[4, 2], [6, 3]]));
        let d = doc(&s);
        for (tool, id) in [("rectangle", rectangle), ("ellipse", ellipse)] {
            assert!(!shape_of(d, id).sheet.sections.iter().any(|section| section.name.as_str() == "Connection"), "{units} {tool}");
            assert!(connection_points(d, 1, id).is_empty(), "{units} {tool}");
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

#[test]
fn a_connector_to_a_drawn_rectangle_is_glued_to_the_whole_shape() {
    let mut s = new_drawing("us");
    let from = draw(&mut s, "rectangle", json!([[1, 2], [3, 3]]));
    let to = draw(&mut s, "rectangle", json!([[5, 2], [7, 3]]));
    let made = run(&mut s, "connector.add", json!({"page": 1, "from": {"id": from}, "to": {"id": to}}));
    assert_eq!((&made["begin"], &made["end"]), (&json!({"id": from, "point": null}), &json!({"id": to, "point": null})), "{made}");
    let rows = glue_rows(doc(&s), id_of(&made));
    let whole: Vec<_> = rows.iter().map(|r| (r.0.as_str(), r.1, r.2, r.3)).collect();
    assert_eq!(whole, [("BeginX", 9, from, 3), ("EndX", 12, to, 3)], "{rows:?}");
    assert_eq!(check_session(&s), Ok(()));
}
