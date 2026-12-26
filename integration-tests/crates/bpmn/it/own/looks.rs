//! The colors, the label places and the label sizes of a BPMN file, as the reader gives them (items 4 and 5).

use diacraft_bpmn::model::{Frame, Look};
use diacraft_bpmn::notes::class;

use super::{diagram, file, link, node, noted, only, process, read, told};

const COLOR: &str = "http://www.omg.org/spec/BPMN/non-normative/color/1.0";

/// A shape of `of` with the attributes `more` and the label `label`.
fn shape(of: &str, more: &str, label: &str) -> String {
    format!(r#"<d:BPMNShape id="S_{of}" bpmnElement="{of}" {more}><c:Bounds x="0" y="0" width="90" height="60"/>{label}</d:BPMNShape>"#)
}

fn drawn(model: &str, body: &str) -> String {
    file(&format!("{model}{}", diagram("p", &format!(r#"xmlns:col="{COLOR}""#), body)))
}

#[test]
fn the_three_colors_of_a_shape_and_an_edge_come_out_in_any_case() {
    let model = r#"<process id="p"><task id="t" name="T"/><task id="u"/><sequenceFlow id="f" name="F" sourceRef="t" targetRef="u"/></process>"#;
    let edge = r##"<d:BPMNEdge id="E" bpmnElement="f" col:border-color="#AbCdEf"><i:waypoint x="0" y="0"/><i:waypoint x="9" y="9"/><d:BPMNLabel col:color="#010203"/></d:BPMNEdge>"##;
    let body = [
        shape("t", r##"col:background-color="#FFCC00" col:border-color="#003366""##, r##"<d:BPMNLabel col:color="#aa0000"/>"##),
        shape("u", "", ""),
        edge.to_owned(),
    ]
    .concat();
    let drawing = read(&drawn(model, &body));
    let painted = Look { fill: Some([255, 204, 0]), line: Some([0, 51, 102]), text: Some([170, 0, 0]) };
    assert_eq!(node(&drawing, "t").look, painted);
    assert_eq!(node(&drawing, "u").look, Look::default());
    assert_eq!(link(&drawing, "f").look, Look { fill: None, line: Some([171, 205, 239]), text: Some([1, 2, 3]) });
    assert_eq!(noted(&drawing, class::EXTENSION_IGNORED), (0, Vec::new()));
}

#[test]
fn a_value_and_an_attribute_that_no_rule_reads_are_counted_once_for_the_namespace() {
    let model = r#"<process id="p"><task id="t"/><task id="u"/></process>"#;
    let body = [
        shape("t", r##"col:background-color="#FFF" col:border-color="red""##, ""),
        shape("u", r##"col:background-color="#12345g" col:border-color="" col:other="1""##, ""),
    ]
    .concat();
    let drawing = read(&drawn(model, &body));
    assert_eq!(noted(&drawing, class::SETTINGS_KEPT), (1, vec![COLOR]));
    assert_eq!([node(&drawing, "t").look, node(&drawing, "u").look], [Look::default(); 2]);
}

#[test]
fn a_label_with_a_box_is_placed_and_one_without_a_height_is_not() {
    let model = r#"<process id="p"><task id="t" name="T"/><task id="u" name="U"/></process>"#;
    let label = |box_: &str| format!(r#"<d:BPMNLabel><c:Bounds {box_}/></d:BPMNLabel>"#);
    let body =
        [shape("t", "", &label(r#"x="96" y="0" width="96" height="48""#)), shape("u", "", &label(r#"x="0" y="0" width="96" height="0""#))].concat();
    let drawing = read(&drawn(model, &body));
    let placed = node(&drawing, "t").label_place;
    assert!(matches!(placed, Some(Frame { size: (width, height), .. }) if width == 1.0 && height == 0.5), "{placed:?}");
    assert_eq!(node(&drawing, "u").label_place, None);
}

/// The file `model` with one diagram of the attributes `more`, `body` on its plane, which names `of`, and `styles` after the plane.
fn styled(model: &str, (of, more): (&str, &str), body: &str, styles: &str) -> String {
    file(&format!(r#"{model}<d:BPMNDiagram {more}><d:BPMNPlane bpmnElement="{of}">{body}</d:BPMNPlane>{styles}</d:BPMNDiagram>"#))
}

fn style(id: &str, size: &str) -> String {
    format!(r#"<d:BPMNLabelStyle id="{id}"><c:Font name="Arial" size="{size}" isBold="true"/></d:BPMNLabelStyle>"#)
}

/// A size from 1 to 400 is taken, in units of the diagram, and any other value sets none. Nothing is told of it.
#[test]
fn a_label_has_the_size_of_the_font_of_its_style() {
    let model = r#"<process id="p"><task id="t" name="T"/></process>"#;
    let body = shape("t", "", r#"<d:BPMNLabel labelStyle="L"/>"#);
    let usable = [("9", 9.0), ("12", 12.0), (" 1 ", 1.0), ("400", 400.0), ("10.5", 10.5)];
    let not = ["", "0", "-3", "0.99", "400.01", "1e9", "NaN", "inf", "12pt"];
    let sizes = usable.map(|(said, size)| (said, Some(size))).into_iter().chain(not.map(|said| (said, None)));
    for (said, size) in sizes {
        for (more, units) in [("", 96.0), (r#"resolution="72""#, 72.0), (r#"resolution="10000""#, 10_000.0)] {
            let drawing = read(&styled(model, ("p", more), &body, &style("L", said)));
            assert_eq!(node(&drawing, "t").text_size, size.map(|size| size / units), "{said:?} {more}");
            assert_eq!(told(&drawing), [class::UNITS_USED], "{said:?} {more}");
        }
    }
}

#[test]
fn a_pool_a_lane_and_a_flow_have_the_size_of_their_labels_too() {
    let model = r#"<collaboration id="k"><participant id="P" processRef="p"/></collaboration><process id="p"><laneSet><lane id="l"/></laneSet><task id="t"/><task id="u"/>
        <sequenceFlow id="f" sourceRef="t" targetRef="u"/></process>"#;
    let label = |id: &str| format!(r#"<d:BPMNLabel labelStyle="{id}"/>"#);
    let edge = format!(r#"<d:BPMNEdge bpmnElement="f"><i:waypoint x="0" y="0"/><i:waypoint x="9" y="9"/>{}</d:BPMNEdge>"#, label("c"));
    let body = [shape("P", "", &label("a")), shape("l", "", &label("b")), shape("t", "", ""), shape("u", "", &label("none")), edge].concat();
    let styles = [style("a", "48"), style("b", "24"), style("c", "12")].concat();
    let drawing = read(&styled(model, ("k", ""), &body, &styles));
    let pool = &only(&drawing).pools[0];
    assert_eq!((pool.text_size, pool.lanes[0].text_size, link(&drawing, "f").text_size), (Some(0.5), Some(0.25), Some(0.125)));
    assert_eq!(["t", "u"].map(|id| node(&drawing, id).text_size), [None; 2], "one without a label, and one whose style the diagram does not have");
}

/// The first style with an id is the one that a label names, and the first font of a style is its font. The styles of another diagram are none of this one.
#[test]
fn a_label_takes_the_first_style_with_its_id_in_its_own_diagram() {
    let model = r#"<process id="p"><task id="t"/></process>"#;
    let body = shape("t", "", r#"<d:BPMNLabel labelStyle="L"/>"#);
    let of = |styles: &str| node(&read(&styled(model, ("p", ""), &body, styles)), "t").text_size;
    assert_eq!(of(&[style("M", "48"), style("L", "24"), style("L", "12")].concat()), Some(0.25));
    assert_eq!(of(&[style("L", "0"), style("L", "12")].concat()), None);
    assert_eq!(of(r#"<d:BPMNLabelStyle id="L"><o:Font size="48"/><c:Font size="24"/><c:Font size="12"/></d:BPMNLabelStyle>"#), Some(0.25));
    assert_eq!(of(r#"<d:BPMNLabelStyle id="L"/>"#), None);
    assert_eq!(of(r#"<d:BPMNLabelStyle><c:Font size="24"/></d:BPMNLabelStyle>"#), None);
    let empty = |styles: &str| format!(r#"<d:BPMNDiagram><d:BPMNPlane bpmnElement="p">{body}</d:BPMNPlane>{styles}</d:BPMNDiagram>"#);
    let two = read(&file(&format!("{model}{}{}", empty(&style("L", "24")), empty(""))));
    assert_eq!(two.pages.iter().map(|page| page.nodes[0].text_size).collect::<Vec<_>>(), [Some(0.25), None]);
}

#[test]
fn a_file_without_colors_says_nothing_of_looks() {
    let drawing = read(&process(r#"<task id="t"/>"#));
    assert_eq!((node(&drawing, "t").look, node(&drawing, "t").label_place, node(&drawing, "t").text_size), (Look::default(), None, None));
    assert!(told(&drawing).iter().all(|told| *told != class::EXTENSION_IGNORED), "{:?}", told(&drawing));
}
