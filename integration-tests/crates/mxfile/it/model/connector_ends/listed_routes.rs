//! Which connectors of a draw.io file are listed for the engine to route, and with what: those alone whose route the reader cannot
//! draw.

use diacraft_mxfile::{Anchor, ToRoute};

use crate::model::edge_vectors::{UNDRAWN, begin, diagram, edge, end, label_cell, near, num, only_connector, pt, route, s_and_t, same_route};
use crate::model::mapping_vectors::shapes_model::{read_cells, vtx};

#[test]
fn m_edge_r3_a_right_angle_connector_with_no_waypoint_is_listed_to_route_with_a_provisional_route() {
    let label = label_cell("l", "e", "hello", 0.5, 12.0);
    let cells = format!("{}{}{}", s_and_t(), edge("e", UNDRAWN, "a", "b", ""), label);
    let read = read_cells(&cells);
    let c = only_connector(&read);
    // Floating ends: S leaves by the middle of its right side, and T is met at the middle of its top; one level leg and one upright leg.
    let (b, e) = (begin(&c), end(&c));
    near(b, (100.0, 25.0), "begin");
    near(e, (350.0, 100.0), "end");
    same_route(&route(&c), &[b, (e.0, b.1), e], "the provisional route");
    assert_eq!((num(&c, "ConFixedCode"), num(&c, "ShapeRouteStyle")), (Some(0.0), Some(1.0)), "ConFixedCode 0: the engine may route it");
    assert_eq!(read.report.to_route.len(), 1);
    let listed = &read.report.to_route[0];
    assert_eq!((listed.page, listed.id), (0, c.id));
    let anchor: &Anchor = listed.label.as_ref().expect("its own label's place: the first label cell's");
    assert_eq!(
        (anchor.t, anchor.d, anchor.offset),
        (0.75, 0.12, (0.0, 0.0)),
        "a share of the way, and the distance to the left of the way, in inches"
    );
    // The reader draws every right-angle style itself, so that none of them is listed; no style, an empty one and a name that no style has are straight.
    let styles = [
        "orthogonalEdgeStyle",
        "segmentEdgeStyle",
        "elbowEdgeStyle",
        "entityRelationEdgeStyle",
        "isometricEdgeStyle",
        "sideToSideEdgeStyle",
        "topToBottomEdgeStyle",
    ];
    for style in styles {
        let read = read_cells(&format!("{}{}", s_and_t(), edge("e", &format!("edgeStyle={style};"), "a", "b", "")));
        assert!(read.report.to_route.is_empty(), "{style}");
        let drawn = only_connector(&read);
        assert_eq!((num(&drawn, "ShapeRouteStyle"), num(&drawn, "ConFixedCode")), (Some(1.0), Some(0.0)), "{style}");
    }
    for style in ["", "edgeStyle=none;", "edgeStyle=customStyleOfAPlugin;"] {
        let read = read_cells(&format!("{}{}", s_and_t(), edge("e", style, "a", "b", "")));
        assert!(read.report.to_route.is_empty(), "{style:?}");
        assert_eq!(
            (num(&only_connector(&read), "ShapeRouteStyle"), num(&only_connector(&read), "ConFixedCode")),
            (Some(2.0), None),
            "{style:?}: straight"
        );
    }
    // An end that is unresolved is not placed: the engine has nothing to route from.
    let read =
        read_cells(&format!("{}{}", vtx("b", "1", "", 300.0, 100.0, 100.0, 50.0), edge("e", UNDRAWN, "ghost", "b", &pt("sourcePoint", 0.0, 0.0))));
    assert_eq!(read.report.to_route.len(), 1, "a free end at its point is placed");
    let read = read_cells(&format!("{}{}", vtx("b", "1", "", 300.0, 100.0, 100.0, 50.0), edge("e", UNDRAWN, "ghost", "b", "")));
    assert!(read.report.to_route.is_empty(), "an end with no place at all is not");
    // The page of each is its position, and each connector has its id.
    let two = format!(
        "<mxfile>{}{}</mxfile>",
        diagram("One", &format!("{}{}", s_and_t(), edge("e", UNDRAWN, "a", "b", ""))),
        diagram("Two", &format!("{}{}", s_and_t(), edge("f", UNDRAWN, "a", "b", "")))
    );
    let read = diacraft_mxfile::read(two.as_bytes(), &diacraft_mxfile::Limits::default()).unwrap();
    assert_eq!(read.report.to_route.iter().map(|t: &ToRoute| (t.page, t.id)).collect::<Vec<_>>(), [(0, 3), (1, 3)]);
}
