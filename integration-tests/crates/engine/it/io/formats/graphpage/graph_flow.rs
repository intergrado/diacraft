//! The lines of a DOT, a Mermaid or a GraphML drawing that DiaCraft lays out follow the way the graph runs: each leaves its box on the side the next rank is on and
//! enters the next box on the side it comes from, so two lines from one box end apart, with their labels. Straight lines and a file with places keep the style they had.

use crate::draw::route::route_around::{drawn, enters, label_box, overlap};
use crate::support::opened::{Opened, assert_near};

/// A box with two children below it, their lines named, in DOT: with short names, and with names that make the children wider than the parent.
const SHORT: &str = r#"digraph { node [shape=box]; a [label="Parent"]; b [label="Left child"]; c [label="Right child"]; a -> b [label="yes"]; a -> c [label="no"]; }"#;
const LONG: &str = r#"digraph { node [shape=box]; a [label="Parent"]; b [label="A child with a long name"]; c [label="Another child, long name"]; a -> b [label="yes"]; a -> c [label="no"]; }"#;

/// The same in Mermaid, with a third rank.
const CHART: &str =
    "flowchart TD\n  A[Parent] -->|yes| B[A child with a long name]\n  A -->|no| C[Another child, long name]\n  C --> D[(Database)]\n";

/// Two children in GraphML, with no places.
const PLAIN: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<graphml xmlns="http://graphml.graphdrawing.org/xmlns"><graph id="g" edgedefault="directed"><node id="a"/><node id="b"/><node id="c"/><edge source="a" target="b"/><edge source="a" target="c"/></graph></graphml>"#;

/// The styles of a flowchart, by the way it runs.
const DOWN: f64 = 5.0;
const RIGHT: f64 = 6.0;
const UP: f64 = 12.0;
const LEFT: f64 = 13.0;

/// Asserts that every line of `o` is of `style`, that it leaves its box and enters the other at the middles of the sides the flow crosses, that no two lines end in one spot, and that the
/// words of no two of the first `named` lines lie on each other and no other line runs through them. A label's ground is drawn behind its words alone, so its block, which is wider than
/// a short word, hides nothing.
#[track_caller]
fn assert_flows(what: &str, o: &Opened, style: f64, named: usize) {
    let (lines, glue) = (o.connectors(), o.glue());
    assert!(lines.len() > 1, "{what}");
    for line in &lines {
        assert_near(what, o.num(*line, "ShapeRouteStyle"), style);
        for (end, cell) in ["BeginX", "EndX"].into_iter().enumerate() {
            let target = glue.iter().filter(|row| row.0 == *line).nth(end).unwrap().2;
            let [left, bottom, right, top] = o.bounds(target);
            let (middle, is_begin) = (((left + right) / 2.0, (bottom + top) / 2.0), end == 0);
            let want = match (style, is_begin) {
                (DOWN, true) | (UP, false) => (middle.0, bottom),
                (DOWN, false) | (UP, true) => (middle.0, top),
                (RIGHT, true) | (LEFT, false) => (right, middle.1),
                _ => (left, middle.1),
            };
            let at = (o.num(*line, cell), o.num(*line, &cell.replace('X', "Y")));
            assert!((at.0 - want.0).abs() < 1.0e-6 && (at.1 - want.1).abs() < 1.0e-6, "{what}: {cell} of {line} is at {at:?}, want {want:?}");
        }
    }
    let heads: Vec<[f64; 2]> = lines.iter().map(|line| ["EndX", "EndY"].map(|cell| o.num(*line, cell))).collect();
    let labels: Vec<[f64; 4]> = lines.iter().take(named).map(|line| label_box(o.doc(), *line)).collect();
    for (at, head) in heads.iter().enumerate() {
        assert!(heads[..at].iter().all(|other| (other[0] - head[0]).hypot(other[1] - head[1]) > 0.1), "{what}: two lines end in one spot: {heads:?}");
    }
    for (at, words) in labels.iter().enumerate() {
        assert!(labels[..at].iter().all(|other| !overlap(*words, *other)), "{what}: two labels lie on each other: {labels:?}");
        for &other in lines.iter().filter(|line| **line != lines[at]) {
            assert!(enters(&drawn(o.doc(), other), *words).is_none(), "{what}: line {other} runs through the words of line {}: {words:?}", lines[at]);
        }
    }
}

#[test]
fn the_lines_of_a_dot_graph_run_the_way_it_says() {
    for source in [SHORT, LONG] {
        for (direction, style) in [("TB", DOWN), ("LR", RIGHT), ("BT", UP), ("RL", LEFT)] {
            for splines in ["", "splines=ortho; "] {
                let text = source.replace("digraph {", &format!("digraph {{ rankdir={direction}; {splines}"));
                let o = Opened::file("graph.dot", text.as_bytes());
                assert_flows(&text, &o, style, 2);
                let appearance = if splines.is_empty() { 2.0 } else { 1.0 };
                assert!(o.connectors().iter().all(|line| (o.num(*line, "ConLineRouteExt") - appearance).abs() < 1.0e-9), "{text}");
            }
        }
    }
}

#[test]
fn the_lines_of_a_mermaid_chart_run_the_way_it_says() {
    for (direction, style) in [("TD", DOWN), ("TB", DOWN), ("LR", RIGHT), ("BT", UP), ("RL", LEFT)] {
        let o = Opened::file("chart.mmd", CHART.replace("TD", direction).as_bytes());
        assert_flows(direction, &o, style, 2);
        assert!(o.connectors().iter().all(|line| (o.num(*line, "ConLineRouteExt") - 2.0).abs() < 1.0e-9), "{direction}");
    }
}

#[test]
fn the_lines_of_a_graphml_graph_with_no_places_run_down() {
    assert_flows("GraphML", &Opened::file("graph.graphml", PLAIN.as_bytes()), DOWN, 0);
}

#[test]
fn straight_lines_and_a_file_with_places_keep_their_style() {
    for splines in ["false", "polyline", "none"] {
        let o = Opened::file("graph.dot", SHORT.replace("digraph {", &format!("digraph {{ splines={splines};")).as_bytes());
        assert!(o.connectors().iter().all(|line| (o.num(*line, "ShapeRouteStyle") - 2.0).abs() < 1.0e-9), "{splines}");
    }
    let placed = r#"digraph { graph [bb="0,0,144,144"]; a [pos="72,126",width=1,height=0.5]; b [pos="72,18",width=1,height=0.5]; a -> b [pos="e,72,36 72,108 72,90 72,70 72,46"] }"#;
    let o = Opened::file("graph.dot", placed.as_bytes());
    let line = o.connectors()[0];
    assert_near("held as the file has it", o.num(line, "ConFixedCode"), 3.0);
    assert_near("its begin", o.num(line, "BeginY"), o.bounds(o.node("a"))[1]);
}
