//! What stands on a flow of an opened file goes where the flow goes: the envelope of a message flow, the line from a data shape, and an association that ends on a flow.

use std::sync::Arc;

use diacraft_doc::{Connect, RuleSet, Section, Validation};
use diacraft_engine::validate::{self, rule_sets};

use super::*;
use crate::draw::shapes::edit::route;

/// Two messages, one that the flow of [`exchange`] brings and one with a shape of its own.
const MESSAGES: &str = r#"<bpmn:message id="M1" name="Invoice"/><bpmn:message id="M2" name="Reminder"/>"#;

/// Straight down from the task `a` to the task `b`, and out of the side of `a` and round to the side of `b`.
const DOWN: &[(f64, f64)] = &[(200.0, 180.0), (200.0, 350.0)];
const ROUND: &[(f64, f64)] = &[(250.0, 140.0), (420.0, 140.0), (420.0, 420.0), (250.0, 420.0)];

/// Level from the task `T` to the task `U`, and between them over a step that is not half way.
const LEVEL: &[(f64, f64)] = &[(100.0, 240.0), (400.0, 240.0)];
const OVER: &[(f64, f64)] = &[(100.0, 240.0), (120.0, 240.0), (120.0, 120.0), (330.0, 120.0), (330.0, 240.0), (400.0, 240.0)];

/// From the data object `D` down to the flow at [`LEVEL`].
const FROM_DATA: &[(f64, f64)] = &[(250.0, 90.0), (250.0, 240.0)];

/// Two pools, one over the other, with a task in each and between the tasks a flow for each of `flows`, by its id, what it says and its edge. `root` stands at the root of the model and `more`
/// in the plane.
fn exchange(root: &str, flows: &[(&str, &str, String)], more: &str) -> String {
    let all: String = flows.iter().map(|(id, says, _)| format!(r#"<bpmn:messageFlow id="{id}" sourceRef="a" targetRef="b" {says}/>"#)).collect();
    let model = format!(
        r#"{root}<bpmn:collaboration id="col"><bpmn:participant id="P" name="Shop" processRef="p"/><bpmn:participant id="Q" name="Bank" processRef="q"/>{all}</bpmn:collaboration>
        <bpmn:process id="p"><bpmn:task id="a"/></bpmn:process><bpmn:process id="q"><bpmn:task id="b"/></bpmn:process>"#
    );
    let shapes = [
        shape("P", [50.0, 50.0, 600.0, 200.0]),
        shape("Q", [50.0, 320.0, 600.0, 200.0]),
        shape("a", [150.0, 100.0, 100.0, 80.0]),
        shape("b", [150.0, 350.0, 100.0, 80.0]),
    ];
    let edges: String = flows.iter().map(|(_, _, edge)| edge.as_str()).collect();
    defs(&format!("{model}{}", diagram_of("col", "", &format!("{}{edges}{more}", shapes.concat()))))
}

/// [`exchange`] with the one flow `m`, which brings the message M1 along `path` in an envelope of the kind `kind`.
fn enveloped(path: &[(f64, f64)], kind: &str) -> String {
    exchange(MESSAGES, &[("m", r#"messageRef="M1""#, edge_with("m", path, &format!(r#"messageVisibleKind="{kind}""#)))], "")
}

/// The tasks T and U with the flow `f` between them, a data object D over them, and the line of data `line`, as it stands in the plane. The flow goes along `path`. The output of T and the input
/// of U are those that the writer makes for such a line.
fn data_on_a_flow(path: &[(f64, f64)], line: &str) -> String {
    let model = r#"<bpmn:task id="T"><bpmn:ioSpecification id="T_io"><bpmn:dataOutput id="x_output_port"/><bpmn:inputSet id="T_inputs"/>
        <bpmn:outputSet id="T_outputs"><bpmn:dataOutputRefs>x_output_port</bpmn:dataOutputRefs></bpmn:outputSet></bpmn:ioSpecification>
        <bpmn:dataOutputAssociation id="x_output"><bpmn:sourceRef>x_output_port</bpmn:sourceRef><bpmn:targetRef>D</bpmn:targetRef></bpmn:dataOutputAssociation></bpmn:task>
        <bpmn:task id="U"><bpmn:ioSpecification id="U_io"><bpmn:dataInput id="x_input_port"/>
        <bpmn:inputSet id="U_inputs"><bpmn:dataInputRefs>x_input_port</bpmn:dataInputRefs></bpmn:inputSet><bpmn:outputSet id="U_outputs"/></bpmn:ioSpecification>
        <bpmn:dataInputAssociation id="x_input"><bpmn:sourceRef>D</bpmn:sourceRef><bpmn:targetRef>x_input_port</bpmn:targetRef></bpmn:dataInputAssociation></bpmn:task>
        <bpmn:sequenceFlow id="f" sourceRef="T" targetRef="U"/><bpmn:dataObjectReference id="D" name="Order"/>"#;
    let shapes = [shape("T", [0.0, 200.0, 100.0, 80.0]), shape("U", [400.0, 200.0, 100.0, 80.0]), shape("D", [230.0, 40.0, 40.0, 50.0])].concat();
    defs(&format!(r#"<bpmn:process id="p">{model}</bpmn:process>{}"#, diagram(&format!("{shapes}{}{line}", edge("f", path)))))
}

/// An edge that names no element, between two things of the diagram.
fn line(from: &str, to: &str, path: &[(f64, f64)]) -> String {
    let points: String = path.iter().map(|(x, y)| format!(r#"<di:waypoint x="{x}" y="{y}"/>"#)).collect();
    format!(r#"<bpmndi:BPMNEdge id="x_di" sourceElement="{from}" targetElement="{to}">{points}</bpmndi:BPMNEdge>"#)
}

/// The tasks T and U with the flow `f` between them and the note N, whose association `x` ends on the flow. The flow is a sequence flow of one process, or a message flow between two pools. `drawn`
/// gives the paths of the flow and of the association in a diagram; without it the file has none.
fn note_on_a_flow(is_message: bool, drawn: Option<[&[(f64, f64)]; 2]>) -> String {
    let note =
        r#"<bpmn:textAnnotation id="N"><bpmn:text>By post</bpmn:text></bpmn:textAnnotation><bpmn:association id="x" sourceRef="N" targetRef="f"/>"#;
    let (of, model, boxes) = if is_message {
        let model = format!(
            r#"<bpmn:collaboration id="col"><bpmn:participant id="P" name="Shop" processRef="p"/><bpmn:participant id="Q" name="Bank" processRef="q"/><bpmn:messageFlow id="f" sourceRef="T" targetRef="U"/>
            {note}</bpmn:collaboration><bpmn:process id="p"><bpmn:task id="T"/></bpmn:process><bpmn:process id="q"><bpmn:task id="U"/></bpmn:process>"#
        );
        let pools = [shape("P", [50.0, 50.0, 600.0, 200.0]), shape("Q", [50.0, 320.0, 600.0, 200.0])].concat();
        ("col", model, format!("{pools}{}{}", shape("T", [150.0, 100.0, 100.0, 80.0]), shape("U", [150.0, 350.0, 100.0, 80.0])))
    } else {
        let model = format!(
            r#"<bpmn:process id="p"><bpmn:task id="T"/><bpmn:task id="U"/><bpmn:sequenceFlow id="f" sourceRef="T" targetRef="U"/>{note}</bpmn:process>"#
        );
        ("p", model, [shape("T", [0.0, 200.0, 100.0, 80.0]), shape("U", [400.0, 200.0, 100.0, 80.0])].concat())
    };
    let plane = drawn.map(|[flow, line]| {
        // The association stands before its flow in the plane.
        let body = [boxes, shape("N", [380.0, 270.0, 100.0, 30.0]), edge("x", line), edge("f", flow)].concat();
        diagram_of(of, "", &body)
    });
    defs(&format!("{model}{}", plane.unwrap_or_default()))
}

/// The place half way along the path that the flow of `of` has now.
fn half_way(o: &Opened, of: &str) -> [f64; 2] {
    let path = route(o.doc(), o.of(of));
    let legs: Vec<_> = path.windows(2).map(|leg| (leg[0], leg[1], (leg[1].0 - leg[0].0).hypot(leg[1].1 - leg[0].1))).collect();
    let mut left = legs.iter().map(|leg| leg.2).sum::<f64>() / 2.0;
    for (from, to, length) in legs {
        if left <= length && length > 0.0 {
            return [from.0 + (to.0 - from.0) * left / length, from.1 + (to.1 - from.1) * left / length];
        }
        left -= length;
    }
    panic!("{of} has no path: {path:?}")
}

/// The records of the glue of the shape `id`.
fn glue(o: &Opened, id: u32) -> Vec<Connect> {
    o.doc().pages.get(0).unwrap().connects.iter().filter(|row| row.from_sheet == id).cloned().collect()
}

fn formula(o: &Opened, id: u32, cell: &str) -> String {
    o.shape(id).sheet.cell(cell).and_then(|cell| cell.formula.text()).unwrap_or_default().to_owned()
}

/// The envelope of `of` stands on the flow `flow`, half way along it.
fn assert_on(o: &Opened, of: &str, flow: &str) {
    assert_all_near(&format!("{of} on {flow}"), &o.nums(of, ["PinX", "PinY"]), &half_way(o, flow));
}

/// The end of the line `x` that meets the flow `f` stands half way along the flow, and the path of the line ends there.
fn assert_meets(o: &Opened, end: &str) {
    let id = o.of("x");
    let found = [o.num(id, &format!("{end}X")), o.num(id, &format!("{end}Y"))];
    let path = route(o.doc(), id);
    assert_all_near(&format!("the end on the flow, of the line {path:?} on {:?}", route(o.doc(), o.of("f"))), &found, &half_way(o, "f"));
    let last = if end == "End" { path[path.len() - 1] } else { path[0] };
    assert_all_near("the path of the line", &[last.0, last.1], &found);
}

fn move_by(o: &mut Opened, of: &str, dx: f64, dy: f64) {
    let id = o.of(of);
    run(&mut o.s, "shape.move", json!({"ids": [id], "dx": dx, "dy": dy}));
}

/// The way in: a message that a flow brings is its envelope, and one with a shape of its own stands where the file says.
#[test]
fn v12_an_envelope_stands_on_the_middle_of_its_flow() {
    let edge = edge_with("m", DOWN, r#"messageVisibleKind="non_initiating""#);
    let o = open(&exchange(MESSAGES, &[("m", r#"name="Bill" messageRef="M1""#, edge)], &shape("M2", [500.0, 270.0, 72.0, 48.0])));
    let (flow, envelope) = (o.of("m"), o.of("M1"));
    assert_eq!((o.master(envelope), o.text("M1"), o.text("m")), ("Message".to_owned(), "Invoice".to_owned(), "Bill".to_owned()));
    assert_eq!(o.rows("M1", ["BpmnInitiating", "BpmnName"]), ["0", "Invoice"]);
    assert_on(&o, "M1", "m");
    // Its pin names the flow's own point, the first, with no distance from it, and no row is written for that.
    let point = format!("LOCTOPAR(PNT(Sheet.{flow}!Connections.X1,Sheet.{flow}!Connections.Y1),Sheet.{flow}!EventXFMod,EventXFMod)");
    for (cell, part) in [("PinX", "PNTX"), ("PinY", "PNTY")] {
        assert_eq!(formula(&o, envelope, cell), format!("{part}({point})+0DL"));
    }
    let held = glue(&o, envelope);
    let records: Vec<_> = held.iter().map(|row| (row.from_cell.as_deref(), row.to_sheet, row.to_part, row.derived)).collect();
    assert_eq!(records, [(Some("PinX"), flow, Some(100), true)]);
    // It is in front of the flow, and the flow is glued as any other.
    let place = |id: u32| o.page_shapes(0).iter().position(|shape| shape.id == id).unwrap();
    assert!(place(envelope) > place(flow));
    assert_eq!(o.ends("m"), o.whole("a", "b"));
    // The other message is a shape like any, glued to nothing.
    assert_eq!((o.master(o.of("M2")), o.text("M2"), o.ends("M2").len()), ("Message".to_owned(), "Reminder".to_owned(), 0));
    assert_eq!(o.rows("M2", ["BpmnInitiating"]), ["1"]);
    assert_eq!(o.classes(), ["bpmn_units_used"]);
    o.doc().validate().unwrap();
}

/// The flow bends when a task moves, and the envelope stays on its path. One step takes both back.
#[test]
fn an_envelope_follows_its_flow_when_a_task_moves() {
    for path in [DOWN, ROUND] {
        let mut o = open(&enveloped(path, "initiating"));
        assert_eq!(o.rows("M1", ["BpmnInitiating"]), ["1"]);
        assert_on(&o, "M1", "m");
        let before = o.nums("M1", ["PinX", "PinY"]);
        for (of, dx, dy) in [("b", 1.5, -0.25), ("a", 0.25, 0.1)] {
            move_by(&mut o, of, dx, dy);
            assert_on(&o, "M1", "m");
        }
        assert_ne!(o.nums("M1", ["PinX", "PinY"]), before);
        run(&mut o.s, "edit.undo", json!({}));
        run(&mut o.s, "edit.undo", json!({}));
        assert_all_near("both are back", &o.nums("M1", ["PinX", "PinY"]), &before);
        o.doc().validate().unwrap();
    }
}

/// The diagram gives the flow no path, so DiaCraft routes it, and the envelope is on the route.
#[test]
fn an_envelope_stands_on_the_route_of_a_flow_without_a_path() {
    let mut o = open(&enveloped(&[], "initiating"));
    o.assert_noted("bpmn_edge_path_invalid", 1, &["m"]);
    assert_on(&o, "M1", "m");
    move_by(&mut o, "b", 2.0, -0.5);
    assert_on(&o, "M1", "m");
    assert!(route(o.doc(), o.of("m")).len() > 2, "the flow bends");
}

#[test]
fn two_flows_that_bring_one_message_have_a_shape_of_it_each() {
    let asks = r#"messageVisibleKind="initiating""#;
    let flows = [("m", r#"messageRef="M1""#, edge_with("m", DOWN, asks)), ("n", r#"messageRef="M1""#, edge_with("n", ROUND, asks))];
    let o = open(&exchange(MESSAGES, &flows, ""));
    let messages: Vec<u32> = o.page_shapes(0).iter().map(|shape| shape.id).filter(|id| o.data(*id, "BpmnId") == "M1").collect();
    assert_eq!(messages.iter().map(|id| o.data(*id, "BpmnName")).collect::<Vec<_>>(), ["Invoice", "Invoice"]);
    for (id, flow) in messages.iter().zip(["m", "n"]) {
        assert_all_near(flow, &[o.num(*id, "PinX"), o.num(*id, "PinY")], &half_way(&o, flow));
        assert_eq!(glue(&o, *id).first().map(|row| row.to_sheet), Some(o.of(flow)));
    }
}

/// Check Diagram has nothing to say of an envelope on its flow, and of the flow nothing it would not say without one.
#[test]
fn a_check_raises_nothing_on_an_envelope() {
    let checked = |text: &str| -> Vec<(u32, u32, String)> {
        let o = open(text);
        let mut drawing = o.doc().clone();
        let sets = [rule_sets::bpmn::bpmn(), rule_sets::diacraft_bpmn(), rule_sets::diacraft()];
        let numbered = (1..).zip(sets).map(|(id, set)| Arc::new(RuleSet { id, ..set })).collect();
        drawing.validation = Arc::new(Validation { rule_sets: numbered, ..Validation::default() });
        let issues = validate::run(&drawing, None).validation.issues;
        issues.iter().filter_map(|issue| Some((issue.rule_set, issue.rule, o.data(issue.shape?, "BpmnId")))).collect()
    };
    let with = checked(&enveloped(ROUND, "initiating"));
    assert!(with.iter().all(|(_, _, of)| of != "M1"), "{with:?}");
    assert_eq!(with, checked(&enveloped(ROUND, "initiating").replace(r#"messageVisibleKind="initiating""#, "")));
}

/// The way in.
#[test]
fn v10_data_on_a_flow_is_glued_to_the_shape_and_to_the_flow() {
    let mut o = open(&data_on_a_flow(LEVEL, &line("S_D", "E_f", FROM_DATA)));
    let id = o.of("x");
    assert_eq!((o.master(id), o.rows("x", ["BpmnDirection"])), ("Association".to_owned(), strings(["One"])));
    let glued = [("BeginX".to_owned(), o.of("D"), 3), ("EndX".to_owned(), o.of("f"), 100)];
    assert_eq!(o.ends("x"), glued);
    assert_meets(&o, "End");
    assert_eq!(o.classes(), ["bpmn_units_used"], "nothing is missing");
    assert_eq!(o.connectors(), 2);
    for (of, dx, dy) in [("U", 0.5, 1.0), ("D", -0.5, 0.25), ("T", 0.0, -0.5)] {
        move_by(&mut o, of, dx, dy);
        assert_meets(&o, "End");
        assert_eq!(o.ends("x"), glued, "{of} moved");
    }
    o.doc().validate().unwrap();
}

/// A flow with corners, a line that starts at the flow, and one that ends off its middle: the end is on the flow's own point.
#[test]
fn a_line_meets_a_flow_with_corners_on_its_path() {
    let mut o = open(&data_on_a_flow(OVER, &line("E_f", "S_D", &[(180.0, 120.0), (250.0, 90.0)])));
    assert_meets(&o, "Begin");
    let mut ends = o.ends("x");
    ends.sort();
    assert_eq!(ends, [("BeginX".to_owned(), o.of("f"), 100), ("EndX".to_owned(), o.of("D"), 3)]);
    move_by(&mut o, "U", 0.0, 1.5);
    assert_meets(&o, "Begin");
}

/// Neither the flow nor the line has a path: both are routed, the line after the flow.
#[test]
fn a_line_to_a_flow_without_a_path_is_routed_after_it() {
    const NONE: &[(f64, f64)] = &[];
    for path in [NONE, LEVEL] {
        for own in [NONE, FROM_DATA] {
            let o = open(&data_on_a_flow(path, &line("S_D", "E_f", own)));
            assert_meets(&o, "End");
            let missing = [path, own].iter().filter(|path| path.is_empty()).count();
            assert_eq!(o.noted("bpmn_edge_path_invalid").0, u64::try_from(missing).unwrap());
        }
    }
}

/// An association with an element of its own is glued to the flow it ends on, along the file's paths, along paths that DiaCraft makes, and on a page that DiaCraft lays out. It stays
/// on the flow when a task moves, and one step takes both back.
#[test]
fn an_association_from_a_note_is_glued_to_its_flow() {
    const NONE: &[(f64, f64)] = &[];
    // Down to the middle of the level flow, and from the side of the note to that of the flow that goes down.
    let lines: [&[(f64, f64)]; 2] = [&[(430.0, 300.0), (250.0, 240.0)], &[(380.0, 285.0), (200.0, 265.0)]];
    for (is_message, path, line) in [(false, LEVEL, lines[0]), (false, OVER, lines[0]), (true, DOWN, lines[1]), (true, ROUND, lines[1])] {
        for drawn in [Some([path, line]), Some([path, NONE]), Some([NONE, NONE]), None] {
            let mut o = open(&note_on_a_flow(is_message, drawn));
            let glued = [("BeginX".to_owned(), o.of("N"), 3), ("EndX".to_owned(), o.of("f"), 100)];
            assert_eq!((o.ends("x"), o.ends("f")), (glued.to_vec(), o.whole("T", "U")), "{is_message} {drawn:?}");
            assert_meets(&o, "End");
            assert_eq!(o.noted("bpmn_end_unglued").0, 0);
            let before = o.nums("x", ["EndX", "EndY"]);
            for (of, dx, dy) in [("U", 0.75, -0.25), ("T", -0.25, 0.1), ("N", 0.5, 0.5)] {
                move_by(&mut o, of, dx, dy);
                assert_meets(&o, "End");
                assert_eq!(o.ends("x"), glued, "{of} moved");
            }
            assert_ne!(o.nums("x", ["EndX", "EndY"]), before, "the flow moved, and the end with it");
            for _ in 0..3 {
                run(&mut o.s, "edit.undo", json!({}));
            }
            assert_all_near("all is back", &o.nums("x", ["EndX", "EndY"]), &before);
            o.doc().validate().unwrap();
        }
    }
}

/// An association has no point of its own, so that a line on one ends at the middle of it, loose and counted.
#[test]
fn an_association_on_an_association_is_loose_and_counted() {
    let body = r#"<bpmn:task id="T"/><bpmn:textAnnotation id="N"/><bpmn:textAnnotation id="M"/><bpmn:association id="y" sourceRef="N" targetRef="T"/>
        <bpmn:association id="x" sourceRef="M" targetRef="y"/>"#;
    let o = open(&process(body));
    assert_eq!(o.ends("x"), [("BeginX".to_owned(), o.of("M"), 3)]);
    assert_all_near("the middle", &o.nums("x", ["EndX", "EndY"]), &half_way(&o, "y"));
    o.assert_noted("bpmn_end_unglued", 1, &["x"]);
}

/// The glue is in the drawing, whatever file it is saved in.
#[test]
fn what_stands_on_a_flow_stays_on_it_in_a_saved_drawing() {
    for extension in ["diacraft", "vsdx", "odg"] {
        for (text, of, task) in [(enveloped(ROUND, "initiating"), "M1", "b"), (data_on_a_flow(OVER, &line("S_D", "E_f", FROM_DATA)), "x", "U")] {
            let mut o = open(&text);
            let dir = Dir::new();
            let path = dir.path(&format!("saved.{extension}"));
            run(&mut o.s, "file.save_as", json!({"path": path, "force": true}));
            let mut s = Session::isolated();
            let result = run(&mut s, "file.open", json!({"path": path}));
            let mut again = Opened { s, result, _dir: dir };
            for moved in [false, true] {
                if moved {
                    move_by(&mut again, task, 0.5, -0.25);
                }
                if of == "x" { assert_meets(&again, "End") } else { assert_on(&again, of, "m") }
            }
        }
    }
}

/// The Shape Data that DiaCraft wrote for a message is the envelope's, and that of the shapes and the flows before it is theirs. The edge says what kind of envelope it is.
#[test]
fn the_rows_of_a_message_come_back_on_its_envelope() {
    let cost = |value: &str| own(&[&format!(r#"name="Cost" value="{value}""#), r#"name="BpmnInitiating" value="false""#]);
    let message = format!(r#"<bpmn:message id="M1" name="Invoice">{}</bpmn:message>"#, cost("3"));
    // A message that no shape shows is a technical detail, which is counted.
    let text = enveloped(DOWN, "initiating").replace(r#"<bpmn:message id="M2" name="Reminder"/>"#, "");
    let text = text.replace(r#"<bpmn:message id="M1" name="Invoice"/>"#, &message);
    let text = text.replace(r#"<bpmn:task id="b"/>"#, &format!(r#"<bpmn:task id="b">{}</bpmn:task>"#, own(&[r#"name="Cost" value="1""#])));
    let text = text.replace(r#"messageRef="M1"/>"#, &format!(r#"messageRef="M1">{}</bpmn:messageFlow>"#, own(&[r#"name="Cost" value="2""#])));
    let o = open(&text);
    assert_eq!(["b", "m", "M1"].map(|of| o.rows(of, ["Cost"])), [["1"], ["2"], ["3"]]);
    assert_eq!((o.rows("M1", ["BpmnInitiating"]), o.classes()), (strings(["1"]), vec!["bpmn_units_used".to_owned()]));
}

/// A flow that nothing stands on holds no point of its own, so that a file without envelopes and data on its flows is drawn as it was.
#[test]
fn a_flow_that_nothing_stands_on_has_its_masters_point() {
    // An instance also holds what its master's formulas come to: a point of its own has a formula of its own.
    let points = |o: &Opened, of: &str| {
        let sheet = &o.shape(o.of(of)).sheet;
        let own = |section: &Section| section.rows.iter().any(|row| row.cells.iter().any(|(_, cell)| cell.owns_formula()));
        sheet.sections.iter().filter(|section| section.name.as_str() == "Connection" && own(section)).count()
    };
    let plain = open(&enveloped(DOWN, "initiating").replace(r#"messageVisibleKind="initiating""#, ""));
    assert_eq!((points(&plain, "m"), points(&open(&enveloped(DOWN, "initiating")), "m")), (0, 1));
    assert_eq!(plain.try_of("M1"), None);
}

/// What no shape shows is told in one line that counts it, and named to nobody who opens the file.
#[test]
fn the_technical_details_of_a_file_are_told_in_one_line() {
    let body = r#"<bpmn:startEvent id="s"><bpmn:timerEventDefinition><bpmn:timeDate>2027-01-01</bpmn:timeDate></bpmn:timerEventDefinition></bpmn:startEvent>
        <bpmn:serviceTask id="t" implementation="urn:pay"><bpmn:standardLoopCharacteristics><bpmn:loopCondition>x</bpmn:loopCondition></bpmn:standardLoopCharacteristics></bpmn:serviceTask>
        <bpmn:callActivity id="c" calledElement="Shipping"/>"#;
    let o = open(&defs(&format!(r#"<bpmn:itemDefinition id="i" structureRef="x"/><bpmn:process id="p" isExecutable="true">{body}</bpmn:process>"#)));
    assert_eq!(o.classes(), ["bpmn_layout_made", "bpmn_details_kept"]);
    // The type, that the process can be run, the date, the implementation, the condition of the loop, and what is called.
    o.assert_noted("bpmn_details_kept", 6, &[]);
    let warnings: Vec<&str> = o.result["file"]["warnings"].as_array().unwrap().iter().map(|said| said.as_str().unwrap()).collect();
    assert_eq!(warnings.iter().filter(|said| said.contains("6 technical details")).count(), 1, "{warnings:?}");
    assert!(["timeDate", "urn:pay", "Shipping"].iter().all(|detail| warnings.iter().all(|said| !said.contains(detail))), "{warnings:?}");
}
