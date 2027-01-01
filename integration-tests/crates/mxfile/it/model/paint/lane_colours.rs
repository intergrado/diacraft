//! Whole drawings whose cells take the colour word `swimlane` from the lane they stand in.

use std::sync::Arc;

use diacraft_doc::Shape;

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, top, vtx, warning};

const BAD: &str = "drawio_style_bad_value";

fn collect(shape: &Arc<Shape>, out: &mut Vec<Arc<Shape>>) {
    out.push(Arc::clone(shape));
    for child in shape.children.iter() {
        collect(child, out);
    }
}

/// The one shape of `shapes` that is `width` px wide.
fn wide(shapes: &[Arc<Shape>], width: u32) -> &Arc<Shape> {
    let want = f64::from(width) / 100.0;
    let mut found = shapes.iter().filter(|shape| (S(shape).n("Width") - want).abs() < 1e-9);
    let first = found.next().unwrap_or_else(|| panic!("no shape {width} px wide"));
    assert!(found.next().is_none(), "one shape is {width} px wide");
    first
}

/// The colour a shape is filled with, none when it has no fill.
fn fill(shape: &Shape) -> Option<String> {
    S(shape).t("FillForegnd").filter(|_| S(shape).n("FillPattern") != 0.0)
}

/// The colour of a shape's line, none when it has no line.
fn line(shape: &Shape) -> Option<String> {
    S(shape).t("LineColor").filter(|_| S(shape).n("LinePattern") != 0.0)
}

/// The shape that is `width` px wide in `shapes`, as its fill and its line.
fn both(shapes: &[Arc<Shape>], width: u32) -> (Option<String>, Option<String>) {
    let shape = wide(shapes, width);
    (fill(shape), line(shape))
}

fn colour(text: &str) -> Option<String> {
    Some(text.to_owned())
}

/// A connector `id` of `parent` of `style` from `source`, to `target` or else to a point of its own.
fn connector(id: &str, parent: &str, style: &str, source: &str, target: Option<&str>) -> String {
    let end = target.map(|target| format!(" target=\"{target}\"")).unwrap_or_default();
    format!(
        "<mxCell id=\"{id}\" style=\"{style}\" edge=\"1\" parent=\"{parent}\" source=\"{source}\"{end}><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"500\" y=\"300\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    )
}

#[test]
fn s_r17_swimlane_in_a_whole_drawing_is_the_colour_of_the_lane_the_cell_stands_in() {
    let both_words = "fillColor=swimlane;strokeColor=swimlane";
    let cells = [
        vtx("outer", "1", "swimlane;startSize=20;fillColor=#A0522D;strokeColor=#00aa00", 0.0, 0.0, 600.0, 500.0),
        vtx("fill_card", "outer", "fillColor=swimlane", 10.0, 30.0, 101.0, 20.0),
        vtx("line_card", "outer", "strokeColor=swimlane", 10.0, 60.0, 102.0, 20.0),
        vtx("group", "outer", "group", 10.0, 90.0, 200.0, 40.0),
        vtx("in_group", "group", both_words, 0.0, 0.0, 103.0, 20.0),
        vtx("own", "outer", "swimlane;startSize=20;fillColor=swimlane;strokeColor=swimlane", 200.0, 30.0, 240.0, 60.0),
        vtx("in_own", "own", both_words, 0.0, 30.0, 104.0, 20.0),
        vtx("inherited", "outer", "swimlane;startSize=20;fillColor=inherit", 200.0, 100.0, 250.0, 60.0),
        vtx("in_inherited", "inherited", "fillColor=swimlane", 0.0, 30.0, 105.0, 20.0),
        vtx("plain_lane", "outer", "swimlane;startSize=20", 200.0, 170.0, 260.0, 60.0),
        vtx("in_plain_lane", "plain_lane", both_words, 0.0, 30.0, 106.0, 20.0),
        vtx("none_lane", "outer", "swimlane;startSize=20;fillColor=none;strokeColor=none", 200.0, 240.0, 270.0, 60.0),
        vtx("in_none_lane", "none_lane", both_words, 0.0, 30.0, 107.0, 20.0),
        vtx("font_card", "outer", "fontColor=swimlane", 10.0, 200.0, 113.0, 20.0),
        vtx("light_card", "outer", "fillColor=light-dark(swimlane, #000000)", 10.0, 230.0, 114.0, 20.0),
        vtx("table", "1", "shape=table;startSize=20;fillColor=#aa00aa;container=1", 700.0, 0.0, 280.0, 100.0),
        vtx("in_table", "table", "fillColor=swimlane", 0.0, 30.0, 108.0, 20.0),
        vtx("row", "1", "shape=tableRow;fillColor=#0000aa;container=1", 700.0, 120.0, 290.0, 40.0),
        vtx("in_row", "row", "fillColor=swimlane", 0.0, 0.0, 109.0, 20.0),
        vtx("outside", "1", both_words, 700.0, 200.0, 110.0, 20.0),
        vtx("from", "1", "", 700.0, 300.0, 111.0, 20.0),
        vtx("to", "outer", "", 10.0, 300.0, 112.0, 20.0),
        connector("e1", "1", "strokeColor=swimlane;strokeWidth=1", "from", Some("to")),
        connector("e2", "1", "strokeColor=swimlane;strokeWidth=2", "to", Some("from")),
        connector("e3", "outer", "strokeColor=swimlane;strokeWidth=3", "to", None),
    ]
    .concat();
    let read = read_cells(&cells);
    assert_eq!(warning(&read, BAD), (1, vec!["fontColor".to_owned()]), "the word is a colour in three keys only");
    let mut all = Vec::new();
    for shape in top(&read) {
        collect(&shape, &mut all);
    }
    let (connectors, shapes): (Vec<_>, Vec<_>) = all.into_iter().partition(|shape| S(shape).has("BeginX"));
    let lane = (colour("#A0522D"), colour("#00AA00"));
    assert_eq!(fill(wide(&shapes, 101)), lane.0, "a card in the lane");
    assert_eq!(line(wide(&shapes, 102)), lane.1, "a card in the lane, its line");
    assert_eq!(both(&shapes, 103), lane, "a card in a group in the lane");
    assert_eq!(both(&shapes, 240), (None, None), "a lane that names itself has no colour");
    assert_eq!(both(&shapes, 104), (None, None), "a card in that lane takes its colour, not the outer lane's");
    assert_eq!(fill(wide(&shapes, 105)), lane.0, "a lane that inherits has the colour it stands for");
    assert_eq!(both(&shapes, 106), (colour("#FFFFFF"), colour("#000000")), "a lane without colour keys");
    assert_eq!(both(&shapes, 107), (None, None), "a lane with none gives none");
    assert_eq!(fill(wide(&shapes, 113)), colour("#FFFFFF"));
    assert_eq!(fill(wide(&shapes, 114)), lane.0, "light-dark's light colour");
    assert_eq!(fill(wide(&shapes, 108)), colour("#AA00AA"), "a table is a lane");
    assert_eq!(fill(wide(&shapes, 109)), colour("#0000AA"), "and a table row");
    assert_eq!(both(&shapes, 110), (colour("#FFFFFF"), colour("#000000")), "a card outside every lane");
    let mut connectors = connectors;
    connectors.sort_by(|a, b| S(a).n("LineWeight").total_cmp(&S(b).n("LineWeight")));
    assert_eq!(
        connectors.iter().map(|edge| line(edge)).collect::<Vec<_>>(),
        [lane.1.clone(), colour("#000000"), lane.1.clone()],
        "a connector takes the lane of its target, else its own"
    );
}

#[test]
fn s_r17_ten_thousand_cards_in_one_lane_in_a_whole_drawing() {
    let mut cells = vtx("lane", "1", "shape=swimlane;fillColor=#123456;strokeColor=#654321", 0.0, 0.0, 1000.0, 20_000.0);
    for i in 0..10_000 {
        cells.push_str(&vtx(&format!("card{i}"), "lane", "fillColor=swimlane;strokeColor=swimlane", 10.0, 30.0 + f64::from(i), 100.0, 10.0));
    }
    let read = read_cells(&cells);
    assert_eq!(read.report.warnings.get(BAD).map_or(0, |noted| noted.count), 0);
    let lane = only(&read);
    assert_eq!(lane.children.len(), 10_000);
    for (i, card) in lane.children.iter().enumerate() {
        assert_eq!((S(card).t("FillForegnd"), S(card).t("LineColor")), (Some("#123456".to_owned()), Some("#654321".to_owned())), "card {i}");
    }
}
