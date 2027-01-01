//! What an expanded sub-process of a page holds, in the plain values of the reader: the model says it, and never the place on the page.

use diacraft_bpmn::model::Page;

use super::{diagram, file, only, process, read, shape};

/// One sub-process in another, with a step, data and a note in the inner one and a step beside each.
const MODEL: &str = r#"<process id="p"><subProcess id="S"><subProcess id="T"><task id="A"/><dataObjectReference id="D"/><textAnnotation id="N"/></subProcess><task id="B"/></subProcess><task id="C"/></process>"#;

/// A plane of shapes, and what holds each step that the page shows.
type Case<'a> = (String, &'a [(&'a str, Option<&'a str>)]);

/// The shape of a sub-process that is drawn open, or closed.
fn drawn(of: &str, is_open: bool, bounds: (f64, f64, f64, f64)) -> String {
    shape(of, bounds).replace(r#" bpmnElement"#, &format!(r#" isExpanded="{is_open}" bpmnElement"#))
}

/// A small shape of each of `of`, all at one place.
fn steps(of: &[&str]) -> String {
    of.iter().map(|of| shape(of, (900.0, 900.0, 90.0, 60.0))).collect()
}

fn outer(is_open: bool) -> String {
    drawn("S", is_open, (0.0, 0.0, 600.0, 400.0))
}

fn inner(is_open: bool) -> String {
    drawn("T", is_open, (50.0, 50.0, 300.0, 200.0))
}

/// Each shape of `page` with what holds it, by their ids.
fn held(page: &Page) -> Vec<(&str, Option<&str>)> {
    let id = |at: usize| page.nodes[at].label.id.as_ref();
    page.nodes.iter().enumerate().map(|(at, node)| (id(at), node.inside.map(id))).collect()
}

#[test]
fn each_shape_says_which_expanded_sub_process_holds_it() {
    let plane = [steps(&["C"]), outer(true), inner(true), steps(&["A", "D", "N", "B"])].concat();
    let drawing = read(&file(&format!("{MODEL}{}", diagram("p", "", &plane))));
    let wanted = [("C", None), ("S", None), ("T", Some("S")), ("A", Some("T")), ("D", Some("T")), ("N", Some("T")), ("B", Some("S"))];
    assert_eq!(held(only(&drawing)), wanted);
    // What it holds may stand in the plane before it, and is still drawn in front of it.
    let plane = [steps(&["A"]), inner(true), outer(true)].concat();
    let drawing = read(&file(&format!("{MODEL}{}", diagram("p", "", &plane))));
    assert_eq!(held(only(&drawing)), [("S", None), ("T", Some("S")), ("A", Some("T"))]);
}

/// The innermost sub-process that the page shows decides. One that draws a step of its own holds it, whatever its shape says. One that is drawn closed and draws none holds nothing, and one without a
/// shape is passed over.
#[test]
fn a_sub_process_that_is_closed_or_not_drawn_holds_nothing() {
    let cases: [Case<'_>; 5] = [
        ([outer(true), inner(false), steps(&["A"])].concat(), &[("S", None), ("T", Some("S")), ("A", Some("T"))]),
        ([outer(true), steps(&["A"])].concat(), &[("S", None), ("A", Some("S"))]),
        ([inner(true), steps(&["A", "B"])].concat(), &[("T", None), ("A", Some("T")), ("B", None)]),
        ([outer(false), steps(&["A", "B"])].concat(), &[("S", None), ("A", Some("S")), ("B", Some("S"))]),
        ([outer(false), steps(&["C"])].concat(), &[("S", None), ("C", None)]),
    ];
    for (plane, wanted) in cases {
        let drawing = read(&file(&format!("{MODEL}{}", diagram("p", "", &plane))));
        assert_eq!(held(only(&drawing)), wanted, "{plane}");
    }
}

/// Each page says it for itself: a step whose sub-process another page shows is in nothing here.
#[test]
fn a_page_says_what_holds_a_step_by_its_own_shapes() {
    let pages = [diagram("p", "", &[outer(true), steps(&["B"])].concat()), diagram("S", "", &steps(&["B"]))].concat();
    let drawing = read(&file(&format!("{MODEL}{pages}")));
    let found: Vec<_> = drawing.pages.iter().map(held).collect();
    assert_eq!(found, [vec![("S", None), ("B", Some("S"))], vec![("B", None)]]);
}

/// A file without a diagram shows its sub-processes closed.
#[test]
fn a_file_without_a_diagram_has_no_shape_in_a_sub_process() {
    let drawing = read(&process(r#"<subProcess id="S"><task id="A"/></subProcess><task id="B"/>"#));
    assert_eq!(held(only(&drawing)), [("S", None), ("B", None)]);
}

/// A start or an end event that is drawn on the edge of the expanded sub-process that holds it is on that edge, and any other step that is drawn there is not. The event may stand a little beside
/// the line.
#[test]
fn a_start_or_end_event_on_the_edge_of_its_sub_process_is_attached_to_it() {
    let model = r#"<process id="p"><subProcess id="S"><startEvent id="In"/><endEvent id="Out"/><intermediateCatchEvent id="Mid"/><task id="A"/></subProcess><startEvent id="Else"/></process>"#;
    let event = |of: &str, middle: (f64, f64)| shape(of, (middle.0 - 18.0, middle.1 - 18.0, 36.0, 36.0));
    let attached = |is_open: bool, places: [(&str, (f64, f64)); 5]| {
        let plane = [outer(is_open), places.iter().map(|(of, middle)| event(of, *middle)).collect()].concat();
        let drawing = read(&file(&format!("{model}{}", diagram("p", "", &plane))));
        let page = only(&drawing);
        let id = |at: usize| page.nodes[at].label.id.to_string();
        page.nodes.iter().enumerate().filter_map(|(at, node)| node.attached.map(|on| [id(at), id(on)])).collect::<Vec<_>>()
    };
    let on_edges = [("In", (0.0, 200.0)), ("Out", (604.0, 200.0)), ("Mid", (300.0, 0.0)), ("A", (300.0, 400.0)), ("Else", (0.0, 100.0))];
    assert_eq!(attached(true, on_edges), [["In", "S"], ["Out", "S"]]);
    assert_eq!(attached(false, on_edges), [["In", "S"], ["Out", "S"]], "one that draws its steps is expanded, whatever its shape says");
    let elsewhere = [("In", (50.0, 200.0)), ("Out", (650.0, 200.0)), ("Mid", (300.0, 0.0)), ("A", (300.0, 400.0)), ("Else", (0.0, 100.0))];
    assert!(attached(true, elsewhere).is_empty(), "inside, and far outside");
}
