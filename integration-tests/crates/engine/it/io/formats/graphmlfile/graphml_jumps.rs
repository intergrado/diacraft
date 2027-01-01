//! A GraphML graph that gives its nodes places takes no line jumps, as its program drew none; one that DiaCraft lays out takes the jumps of a new page.

use diacraft_engine::Session;
use serde_json::json;

use crate::support::jump_rows::jump_code;
use crate::{run, support::native_common::Dir};

/// A graph of two nodes and an edge between them, where each of the first `placed` nodes has a place.
fn graph(placed: usize) -> String {
    let node = |at: usize| {
        let geometry = format!(r#"<data key="n"><y:ShapeNode><y:Geometry x="{}" y="0" width="60" height="30"/></y:ShapeNode></data>"#, at * 200);
        format!(r#"<node id="n{at}">{}</node>"#, if at < placed { geometry.as_str() } else { "" })
    };
    let (first, second) = (node(0), node(1));
    format!(
        r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:y="http://www.yworks.com/xml/graphml"><key id="n" for="node" yfiles.type="nodegraphics"/><graph edgedefault="directed">{first}{second}<edge source="n0" target="n1"/></graph></graphml>"#
    )
}

/// The code of the page of the graph `text`, opened.
fn code_of(text: &str) -> u64 {
    let dir = Dir::new();
    let path = dir.write("g.graphml", text.as_bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    jump_code(&mut s)
}

#[test]
fn a_graph_that_places_every_node_takes_no_jumps() {
    assert_eq!(code_of(&graph(2)), 0);
}

#[test]
fn a_graph_that_diacraft_lays_out_takes_the_jumps_of_a_new_page() {
    assert_eq!(code_of(&graph(0)), 1, "no places");
    assert_eq!(code_of(&graph(1)), 1, "places for some nodes only");
}
