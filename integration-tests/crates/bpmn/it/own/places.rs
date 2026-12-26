//! The page that DiaCraft's own plane says it is, and the text of an association on its edge.

use diacraft_bpmn::model::{Page, Place};
use diacraft_bpmn::notes::class;

use super::{diagram, file, link, node, only, read, shape, told};

const FLOW: &str = r#"<process id="p"><startEvent id="s"/><task id="t"/><sequenceFlow id="f" sourceRef="s" targetRef="t"/></process>"#;

const PAGE: &str = r#"y:pageX="111" y:pageY="0" y:pageWidth="816" y:pageHeight="1056""#;

fn shown() -> String {
    let edge = r#"<d:BPMNEdge id="E_f" bpmnElement="f"><i:waypoint x="30" y="96"/><i:waypoint x="351" y="96"/></d:BPMNEdge>"#;
    format!("{}{}{edge}", shape("s", (0.0, 81.0, 30.0, 30.0)), shape("t", (351.0, 60.0, 96.0, 72.0)))
}

fn page_of(more: &str) -> Page {
    let mut drawing = read(&file(&format!("{FLOW}{}", diagram("p", more, &shown()))));
    assert_eq!(told(&drawing), [class::UNITS_USED], "{more}");
    drawing.pages.remove(0)
}

fn pin(page: &Page, at: usize) -> (f64, f64) {
    let Place::At(frame) = page.nodes[at].place else { panic!("{:?}", page.nodes[at]) };
    frame.centre
}

fn near((x, y): (f64, f64), (wanted_x, wanted_y): (f64, f64)) -> bool {
    (x - wanted_x).abs() < 1.0e-9 && (y - wanted_y).abs() < 1.0e-9
}

/// The way in: the start event stands an inch to the left of the page.
#[test]
fn a_plane_with_the_page_of_diacraft_has_its_size_and_every_shape_at_its_place() {
    let page = page_of(PAGE);
    assert_eq!((page.size, page.origin), (Some((8.5, 11.0)), Some((111.0, 0.0))));
    assert!(near(pin(&page, 0), (-1.0, 10.0)) && near(pin(&page, 1), (3.0, 10.0)), "{:?}", page.nodes);
    assert!(near(page.links[0].path[0], (-0.84375, 10.0)) && near(page.links[0].path[1], (2.5, 10.0)), "{:?}", page.links);
}

/// A page that was fitted round another program's drawing begins half an inch before it, which may be left of the diagram's own corner and above it.
#[test]
fn a_page_may_begin_before_the_diagram_does() {
    let page = page_of(r#"y:pageX="-48" y:pageY="-0.5" y:pageWidth="816" y:pageHeight="1056""#);
    assert_eq!((page.size, page.origin), (Some((8.5, 11.0)), Some((-48.0, -0.5))));
    assert!(near(pin(&page, 0), ((15.0 + 48.0) / 96.0, 11.0 - 96.5 / 96.0)), "{:?}", page.nodes);
}

#[test]
fn a_page_with_nothing_on_it_has_its_size_too() {
    let drawing = read(&file(&format!("{FLOW}{}", diagram("p", PAGE, ""))));
    assert_eq!((only(&drawing).size, only(&drawing).origin), (Some((8.5, 11.0)), Some((111.0, 0.0))));
    let drawing = read(&file(&format!("{FLOW}{}", diagram("p", "", ""))));
    assert_eq!((only(&drawing).size, only(&drawing).origin), (None, None));
}

/// One number of the four that is missing or cannot be used, and the page is fitted round the drawing as any other program's is.
#[test]
fn a_page_with_a_number_that_cannot_be_used_is_fitted_round_the_drawing() {
    let fitted = page_of("");
    assert_eq!(fitted.origin, Some((-48.0, 12.0)));
    let numbers = [("pageX", "111"), ("pageY", "0"), ("pageWidth", "816"), ("pageHeight", "1056")];
    let with = |at: usize, value: Option<&str>| {
        let said = numbers.iter().enumerate().filter_map(|(place, (name, number))| {
            let value = if place == at { value? } else { *number };
            Some(format!(r#"y:{name}="{value}" "#))
        });
        said.collect::<String>()
    };
    for (at, (name, _)) in numbers.iter().enumerate() {
        for value in [None, Some("NaN"), Some("inf"), Some("1000000.5"), Some("-1000001"), Some(""), Some("8 in")] {
            assert_eq!(page_of(&with(at, value)), fitted, "{name} {value:?}");
        }
    }
    for at in [2, 3] {
        for value in ["-1", "0", "-0"] {
            assert_eq!(page_of(&with(at, Some(value))), fitted, "{} {value}", numbers[at].0);
        }
    }
    // The four are DiaCraft's own. Those of another program and those of no namespace say nothing here.
    assert_eq!(page_of(r#"pageX="111" pageY="0" pageWidth="816" pageHeight="1056""#), fitted);
}

/// The schema of the diagram lets every thing in it hold an extension, before all else.
#[test]
fn a_thing_of_a_diagram_may_begin_with_an_extension() {
    let extension = r#"<i:extension><y:unknown y:pageX="5"/></i:extension>"#;
    let labelled = |extension: &str| {
        let label = format!(r#"<d:BPMNLabel>{extension}<c:Bounds x="0" y="0" width="400" height="9"/></d:BPMNLabel>"#);
        let shape = format!(r#"<d:BPMNShape bpmnElement="s">{extension}<c:Bounds x="0" y="81" width="30" height="30"/>{label}</d:BPMNShape>"#);
        let edge = format!(r#"<d:BPMNEdge bpmnElement="f">{extension}<i:waypoint x="30" y="96"/><i:waypoint x="351" y="96"/>{label}</d:BPMNEdge>"#);
        read(&file(&format!("{FLOW}{}", diagram("p", "", &format!("{extension}{shape}{}{edge}", self::shape("t", (351.0, 60.0, 96.0, 72.0)))))))
    };
    assert_eq!(labelled(extension), labelled(""));
}

#[test]
fn the_text_of_an_association_is_on_its_edge() {
    let body = r#"<process id="p"><task id="a"><dataInputAssociation id="d"><sourceRef>r</sourceRef></dataInputAssociation></task><task id="b"/>
        <dataObjectReference id="r"/><textAnnotation id="n"/><association id="h" sourceRef="n" targetRef="a"/><association id="g" name="Own" sourceRef="n" targetRef="b"/>
        <sequenceFlow id="f" sourceRef="a" targetRef="b"/></process>"#;
    let shapes: String = ["a", "b", "r", "n"].iter().map(|of| shape(of, (0.0, 0.0, 9.0, 9.0))).collect();
    let edge =
        |of: &str| format!(r#"<d:BPMNEdge bpmnElement="{of}" y:name="see {of}"><i:waypoint x="0" y="0"/><i:waypoint x="9" y="9"/></d:BPMNEdge>"#);
    let edges: String = ["d", "h", "g", "f"].iter().map(|of| edge(of)).collect();
    let drawing = read(&file(&format!("{body}{}", diagram("p", "", &format!("{shapes}{edges}")))));
    let found = ["d", "h", "g", "f"].map(|id| (link(&drawing, id).label.name.as_ref(), link(&drawing, id).label.text.as_ref()));
    // A sequence flow has a name of its own in BPMN, so an empty one is what another program left of it.
    assert_eq!(found, [("see d", "see d"), ("see h", "see h"), ("Own", "Own"), ("", "")]);
    assert_eq!(node(&drawing, "a").label.name.as_ref(), "");
}

/// Lanes that the file has places for and no participant get a pool whose strip is before them, so that they and what stands in them stay where they are.
#[test]
fn lanes_without_a_participant_stay_where_the_file_has_them() {
    let model = r#"<process id="p"><laneSet id="L"><lane id="A"/><lane id="B"/></laneSet><task id="t"/></process>"#;
    let lanes = |more: &str, boxes: [(f64, f64, f64, f64); 2]| {
        let lanes: String = [("A", boxes[0]), ("B", boxes[1])].into_iter().map(|(of, bounds)| shape(of, bounds)).collect();
        let lanes = lanes.replace(" bpmnElement", &format!("{more} bpmnElement"));
        let drawing = read(&file(&format!("{model}{}", diagram("p", "", &[lanes, shape("t", (300.0, 120.0, 96.0, 48.0))].concat()))));
        let page = only(&drawing);
        let (Place::At(pool), Place::At(task)) = (page.pools[0].place, page.nodes[0].place) else { panic!("no place") };
        let thick: Vec<f64> = page.pools[0].lanes.iter().map(|lane| lane.thickness).collect();
        assert_eq!((page.pools[0].strip, thick), (Some(0.5), vec![1.0, 2.0]));
        // From the upper left corner of the task to that of the pool, and the size of the pool, all in inches.
        (task.left() - pool.left(), pool.top() - task.top(), pool.size, page.origin.unwrap())
    };
    let level = lanes("", [(192.0, 96.0, 480.0, 96.0), (192.0, 192.0, 480.0, 192.0)]);
    // The strip is 48 units wide, and the page has 48 units round everything.
    assert_eq!(level, (1.625, 0.25, (5.5, 3.0), (96.0, 48.0)));
    let upright = lanes(r#" isHorizontal="false""#, [(192.0, 96.0, 96.0, 480.0), (288.0, 96.0, 192.0, 480.0)]);
    assert_eq!(upright, (1.125, 0.75, (3.0, 5.5), (144.0, 0.0)));
}
