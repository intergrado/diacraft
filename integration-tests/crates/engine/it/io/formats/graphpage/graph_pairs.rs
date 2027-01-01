//! Two lines and more between the same two shapes of a drawing with layers: each goes past the shapes in between on a way of its own, and their labels stand apart. A DOT, Mermaid,
//! GraphML and BPMN file with no layout, and Re-Layout Page.

use diacraft_doc::Document;
use serde_json::json;

use crate::draw::route::route_around::{box_of, drawn, enters, label_box, overlap};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::support::opened::Opened;
use crate::{blank_session, run};

/// The least distance between the ways of two lines of a pair where they pass a shape, in inches: less than the layout keeps between two lines, and more than a line is wide.
const APART: f64 = 0.08;

/// The two lines from U to R of a chain U, M, F, R, with a label each.
const SAME: &str = "flowchart TD\n U[User]-->M[Minter]\n M-->F[Conversion of money]\n F-->R[Redeemer]\n U-->|d|R\n U-->|e|R\n";

/// Three lines from U to R.
const THREE: &str = "flowchart TD\n U-->M\n M-->F\n F-->R\n U-->R\n U-->R\n U-->R\n";

/// Two lines from U to R of a flow from left to right.
const LEVEL: &str = "flowchart LR\n U-->M\n M-->F\n F-->R\n U-->R\n U-->R\n";

/// One line each way, with a label each, and a second shape after F.
const BOTH_WAYS: &str =
    "flowchart TD\n U[User]-->|a|M[Minter]\n M-->|b|F[Conversion of money]\n F-->|c|R[Redeemer]\n F-->|t|T[Fund]\n U-->|d|R\n R-->|e|U\n";

/// The shapes a DOT file joins, two lines from U to R past them.
const DOT: &str = "digraph { node [shape=box]; U->M->F->R; U->R; U->R }";

/// The shapes that connector `id` is glued to.
fn ends(d: &Document, id: u32) -> Vec<u32> {
    let mut ends: Vec<u32> = d.page(1).unwrap().connects.iter().filter(|c| c.from_sheet == id).map(|c| c.to_sheet).collect();
    ends.sort_unstable();
    ends
}

/// Where the path `path` runs across at `along`, taking `is_level` as the flow running along x.
fn across_at(path: &[(f64, f64)], is_level: bool, along: f64) -> Option<f64> {
    let turned = |p: (f64, f64)| if is_level { p } else { (p.1, p.0) };
    path.windows(2).find_map(|leg| {
        let (a, b) = (turned(leg[0]), turned(leg[1]));
        let (low, high) = (a.0.min(b.0), a.0.max(b.0));
        (low <= along && along <= high && high - low > 1e-9).then_some(a.1 + (b.1 - a.1) * (along - a.0) / (b.0 - a.0))
    })
}

fn middle(d: &Document, id: u32) -> (f64, f64) {
    let [left, bottom, right, top] = box_of(d, id);
    ((left + right) / 2.0, (bottom + top) / 2.0)
}

/// No line goes through a shape that is not its end, the lines of a pair keep apart past the shapes between their ends, and no two labels lie on each other.
fn assert_apart(d: &Document, lines: &[u32], name: &str) {
    let mut nodes: Vec<u32> = lines.iter().flat_map(|id| ends(d, *id)).collect();
    nodes.sort_unstable();
    nodes.dedup();
    for &id in lines {
        let path = drawn(d, id);
        for &node in nodes.iter().filter(|node| !ends(d, id).contains(node)) {
            assert!(enters(&path, box_of(d, node)).is_none(), "{name}: line {id} goes through shape {node}: {path:?} {:?}", box_of(d, node));
        }
    }
    for (at, &one) in lines.iter().enumerate() {
        for &other in lines.iter().skip(at + 1).filter(|other| ends(d, **other) == ends(d, one)) {
            let (from, to) = (middle(d, ends(d, one)[0]), middle(d, ends(d, one)[1]));
            let is_level = (from.0 - to.0).abs() > (from.1 - to.1).abs();
            let turned = |p: (f64, f64)| if is_level { p } else { (p.1, p.0) };
            let (low, high) = (turned(from).0.min(turned(to).0), turned(from).0.max(turned(to).0));
            for &node in nodes.iter().filter(|node| !ends(d, one).contains(node)) {
                let along = turned(middle(d, node)).0;
                if along <= low || along >= high {
                    continue;
                }
                let paths = [drawn(d, one), drawn(d, other)].map(|path| across_at(&path, is_level, along));
                let [Some(a), Some(b)] = paths else { panic!("{name}: lines {one} and {other} do not pass shape {node}: {paths:?}") };
                assert!((a - b).abs() >= APART, "{name}: lines {one} and {other} run at {a} and {b} beside shape {node}");
            }
        }
    }
    let named: Vec<u32> = lines.iter().copied().filter(|id| d.page(1).unwrap().shapes.iter().any(|s| s.id == *id && s.text.is_some())).collect();
    for (at, &one) in named.iter().enumerate() {
        for &other in named.iter().skip(at + 1) {
            assert!(
                !overlap(label_box(d, one), label_box(d, other)),
                "{name}: the labels of {one} and {other}: {:?} {:?}",
                label_box(d, one),
                label_box(d, other)
            );
        }
    }
}

/// The lines of a pair hold their order all the way from the one end to the other: the one that runs outside past the shapes is nowhere inside the other.
fn assert_in_order(d: &Document, lines: &[u32], name: &str) {
    let mut pairs = 0;
    for (at, &one) in lines.iter().enumerate() {
        for &other in lines.iter().skip(at + 1).filter(|other| ends(d, **other) == ends(d, one)) {
            let (from, to) = (middle(d, ends(d, one)[0]), middle(d, ends(d, one)[1]));
            let is_level = (from.0 - to.0).abs() > (from.1 - to.1).abs();
            let [from, to] = [from, to].map(|p| if is_level { p.0 } else { p.1 });
            let (low, high) = (from.min(to), from.max(to));
            let paths = [drawn(d, one), drawn(d, other)];
            let apart: Vec<f64> = (1..200)
                .filter_map(|step| {
                    let along = low + (high - low) * f64::from(step) / 200.0;
                    let [a, b] = [&paths[0], &paths[1]].map(|path| across_at(path, is_level, along));
                    Some(a? - b?)
                })
                .filter(|apart| apart.abs() > 0.01)
                .collect();
            assert!(!apart.is_empty(), "{name}: lines {one} and {other} run over each other");
            assert!(apart.iter().all(|a| (*a > 0.0) == (apart[0] > 0.0)), "{name}: lines {one} and {other} cross: {paths:?}");
            pairs += 1;
        }
    }
    assert!(pairs > 0, "{name}");
}

/// The drawing that the file called `file` with the text `text` opens as, checked.
fn assert_opens_apart(file: &str, text: &str) {
    let o = Opened::file(file, text.as_bytes());
    assert_apart(o.doc(), &o.connectors(), text);
}

#[test]
fn a_second_line_of_a_mermaid_pair_goes_past_the_shapes_in_between() {
    assert_opens_apart("same2.mmd", SAME);
}

#[test]
fn three_lines_of_a_mermaid_pair_each_have_a_way() {
    assert_opens_apart("d3.mmd", THREE);
}

#[test]
fn the_lines_of_a_pair_of_a_flow_from_left_to_right_each_have_a_way() {
    assert_opens_apart("d4.mmd", LEVEL);
}

#[test]
fn a_line_there_and_a_line_back_between_two_shapes_each_have_a_way() {
    assert_opens_apart("two.mmd", BOTH_WAYS);
}

#[test]
fn the_lines_of_a_dot_pair_each_have_a_way_however_they_are_drawn() {
    for splines in ["true", "ortho", "polyline"] {
        assert_opens_apart("d1.dot", &DOT.replacen('{', &format!("{{ splines={splines};"), 1));
    }
    assert_opens_apart("d1.dot", DOT);
    assert_opens_apart("cluster.dot", "digraph { node [shape=box]; subgraph cluster_a { U->M->F->R; U->R; U->R } }");
}

#[test]
fn the_lines_of_a_pair_keep_their_order_along_the_whole_way_in_every_direction() {
    for direction in ["TB", "LR", "BT", "RL"] {
        for (file, text) in [
            ("d1.dot", DOT.replacen('{', &format!("{{ rankdir={direction};"), 1)),
            ("d1t.dot", DOT.replacen('{', &format!("{{ rankdir={direction}; splines=true;"), 1)),
            ("d3.mmd", THREE.replace("TD", direction)),
            ("d4.mmd", LEVEL.replace("LR", direction)),
            ("same2.mmd", SAME.replace("TD", direction)),
            ("two.mmd", BOTH_WAYS.replace("TD", direction)),
        ] {
            let o = Opened::file(file, text.as_bytes());
            assert_apart(o.doc(), &o.connectors(), &text);
            assert_in_order(o.doc(), &o.connectors(), &text);
        }
    }
}

#[test]
fn a_graphml_pair_with_no_layout_has_a_way_for_each_line() {
    let node = |id: &str| format!("<node id=\"{id}\"/>");
    let edge = |a: &str, b: &str| format!("<edge source=\"{a}\" target=\"{b}\"/>");
    let text = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><graphml xmlns=\"http://graphml.graphdrawing.org/xmlns\"><graph edgedefault=\"directed\">{}{}{}{}{}{}{}{}{}</graph></graphml>",
        node("U"),
        node("M"),
        node("F"),
        node("R"),
        edge("U", "M"),
        edge("M", "F"),
        edge("F", "R"),
        edge("U", "R"),
        edge("U", "R"),
    );
    assert_opens_apart("pair.graphml", &text);
}

#[test]
fn a_bpmn_pair_with_no_layout_has_a_way_for_each_line() {
    let task = |id: &str| format!("<task id=\"{id}\" name=\"{id}\"/>");
    let flow = |id: &str, a: &str, b: &str| format!("<sequenceFlow id=\"{id}\" name=\"{id}\" sourceRef=\"{a}\" targetRef=\"{b}\"/>");
    let text = format!(
        "<definitions xmlns=\"http://www.omg.org/spec/BPMN/20100524/MODEL\"><process id=\"p\">{}{}{}{}{}{}{}{}{}</process></definitions>",
        task("U"),
        task("M"),
        task("F"),
        task("R"),
        flow("um", "U", "M"),
        flow("mf", "M", "F"),
        flow("fr", "F", "R"),
        flow("d", "U", "R"),
        flow("e", "U", "R"),
    );
    assert_opens_apart("pair.bpmn", &text);
}

/// Straight connectors stay one leg through the shapes, as they do for one line, so both appearances here are of right-angle connectors.
#[test]
fn re_layout_page_gives_each_line_of_a_pair_a_way_of_its_own() {
    for appearance in ["straight", "curved"] {
        let mut s = blank_session();
        let boxes = [1.0, 3.0, 5.0, 7.0].map(|x| drop_shape(&mut s, "legacy.rectangle", x, 4.0));
        let join = |s: &mut diacraft_engine::Session, from: usize, to: usize| {
            id_of(&run(s, "connector.add", json!({"from": {"id": boxes[from]}, "to": {"id": boxes[to]}})))
        };
        let lines: Vec<u32> = [(0, 1), (1, 2), (2, 3), (0, 3), (0, 3), (3, 0)].iter().map(|&(a, b)| join(&mut s, a, b)).collect();
        for (&id, text) in lines.iter().skip(3).zip(["first", "second", "back"]) {
            run(&mut s, "shape.set_text", json!({"id": id, "text": text}));
        }
        let params = json!({"style": "flowchart", "direction": "top_to_bottom", "connector_style": "right_angle", "appearance": appearance, "apply_routing": true});
        run(&mut s, "page.relayout", params);
        assert_apart(doc(&s), &lines, appearance);
    }
}
