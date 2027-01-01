//! A sub-process whose shape does not say that it is expanded, while its diagram draws what it holds, is open: it holds its content in the drawing, is saved with it inside, and counts as one
//! process.

use diacraft_engine::process_doc::{self, Options, Words};
use diacraft_report::Outline;

use super::scopes::{held_by, scope, set};
use super::sub_process_pages::{led, links};
use super::*;

/// A start, a sub-process `U` of a start, a task and an end, and an end, all on one diagram, and what the shape of `U` says of `isExpanded` at `{SAID}`.
const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" xmlns:bpsim="http://www.bpsim.org/schemas/1.0" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" id="D" targetNamespace="http://x">
<process id="P" isExecutable="false"><startEvent id="S"/><sequenceFlow id="F1" sourceRef="S" targetRef="U"/><subProcess id="U" name="Check order"><startEvent id="S2"/><sequenceFlow id="G1" sourceRef="S2" targetRef="I"/><userTask id="I" name="Look up"/><sequenceFlow id="G2" sourceRef="I" targetRef="E2"/><endEvent id="E2"/></subProcess><sequenceFlow id="F2" sourceRef="U" targetRef="E"/><endEvent id="E"/></process>
<bpmndi:BPMNDiagram id="DI"><bpmndi:BPMNPlane id="PL" bpmnElement="P"><bpmndi:BPMNShape id="sS" bpmnElement="S"><dc:Bounds x="100" y="162" width="36" height="36"/></bpmndi:BPMNShape><bpmndi:BPMNShape id="sU" bpmnElement="U"{SAID}><dc:Bounds x="200" y="80" width="340" height="200"/></bpmndi:BPMNShape><bpmndi:BPMNShape id="sE" bpmnElement="E"><dc:Bounds x="600" y="162" width="36" height="36"/></bpmndi:BPMNShape><bpmndi:BPMNEdge id="eF1" bpmnElement="F1"><di:waypoint x="136" y="180"/><di:waypoint x="200" y="180"/></bpmndi:BPMNEdge><bpmndi:BPMNEdge id="eF2" bpmnElement="F2"><di:waypoint x="540" y="180"/><di:waypoint x="600" y="180"/></bpmndi:BPMNEdge><bpmndi:BPMNShape id="sS2" bpmnElement="S2"><dc:Bounds x="220" y="162" width="36" height="36"/></bpmndi:BPMNShape><bpmndi:BPMNShape id="sI" bpmnElement="I"><dc:Bounds x="300" y="140" width="100" height="80"/></bpmndi:BPMNShape><bpmndi:BPMNShape id="sE2" bpmnElement="E2"><dc:Bounds x="450" y="162" width="36" height="36"/></bpmndi:BPMNShape><bpmndi:BPMNEdge id="eG1" bpmnElement="G1"><di:waypoint x="256" y="180"/><di:waypoint x="300" y="180"/></bpmndi:BPMNEdge><bpmndi:BPMNEdge id="eG2" bpmnElement="G2"><di:waypoint x="400" y="180"/><di:waypoint x="450" y="180"/></bpmndi:BPMNEdge></bpmndi:BPMNPlane></bpmndi:BPMNDiagram>
</definitions>
"#;

/// What the shape of `U` says of `isExpanded` when it says nothing, and when it says that it is not.
const UNSAID: [&str; 2] = ["", r#" isExpanded="false""#];
const SAID_OPEN: &str = r#" isExpanded="true""#;
/// The box of `U` in [`SAMPLE`], which holds its steps, and a box of the size that a closed one has, which they stand beyond.
const BIG: &str = r#"<dc:Bounds x="200" y="80" width="340" height="200"/>"#;
const SMALL: &str = r#"<dc:Bounds x="200" y="80" width="100" height="80"/>"#;
/// What `U` holds in [`SAMPLE`].
const HELD: [&str; 5] = ["S2", "I", "E2", "G1", "G2"];
/// The elements of [`SAMPLE`] that have a shape.
const SHAPES: [&str; 6] = ["S", "U", "E", "S2", "I", "E2"];
/// A box for `I` that stands far from the one of `U`.
const FAR: &str = r#"<dc:Bounds x="700" y="140" width="100" height="80"/>"#;

fn sample(said: &str) -> String {
    SAMPLE.replace("{SAID}", said)
}

/// Where each shape of [`SAMPLE`] is, and its size.
fn places(o: &Opened) -> Vec<[f64; 4]> {
    SHAPES.iter().map(|of| o.nums(of, ["PinX", "PinY", "Width", "Height"])).collect()
}

/// The file that a Save As of the drawing writes.
fn saved(o: &mut Opened) -> String {
    let dir = Dir::new();
    run(&mut o.s, "file.save_as", json!({"path": dir.path("s.bpmn")}));
    String::from_utf8(dir.read("s.bpmn")).unwrap()
}

/// The element `tag` of the id `id` in the file, with all it holds. It holds none of its own tag.
fn element<'a>(text: &'a str, tag: &str, id: &str) -> &'a str {
    let from = text.find(&format!(r#"<{tag} id="{id}""#)).unwrap_or_else(|| panic!("no {tag} {id} in {text}"));
    let held = &text[from..];
    &held[..held.find(&format!("</{tag}>")).unwrap_or_else(|| panic!("{tag} {id} is empty in {text}"))]
}

/// The line of the shape of the element `id`.
fn shape_line<'a>(text: &'a str, id: &str) -> &'a str {
    let of = format!(r#"bpmnElement="{id}""#);
    text.lines().find(|line| line.contains("<bpmndi:BPMNShape ") && line.contains(&of)).unwrap_or_else(|| panic!("no shape of {id} in {text}"))
}

/// `U` holds what the model puts in it, is drawn without the plus mark, and the rest is in no sub-process.
#[track_caller]
fn assert_open(o: &mut Opened, what: &str) {
    assert_eq!(held_by(o, "U"), set(HELD), "{what}");
    assert_eq!(o.master(o.of("U")), "Expanded Sub-Process", "{what}: no plus mark");
    let scopes = SHAPES.map(|of| scope(o, of));
    assert_eq!(scopes, ["", "", "", "U", "U", "U"].map(str::to_owned), "{what}");
}

/// Case 1: both samples open as the one that says `true` does.
#[test]
fn a_sub_process_that_does_not_say_it_is_expanded_opens_with_its_steps_in_it() {
    let said_open = open(&sample(SAID_OPEN));
    for said in UNSAID {
        let mut o = open(&sample(said));
        assert_open(&mut o, said);
        assert_eq!(o.classes(), said_open.classes(), "{said}: nothing more is told");
        assert_eq!(places(&o), places(&said_open), "{said}");
        o.doc().validate().unwrap();
    }
}

/// Case 1: what is saved has the steps and their flows inside the sub-process, and opens the same.
#[test]
fn a_save_writes_the_steps_inside_the_sub_process_and_says_it_is_expanded() {
    for said in UNSAID {
        let mut o = open(&sample(said));
        let text = saved(&mut o);
        let inside = element(&text, "bpmn:subProcess", "U");
        for id in HELD {
            let of = format!(r#" id="{id}""#);
            assert_eq!((inside.matches(&of).count(), text.matches(&of).count()), (1, 1), "{said} {id}: {text}");
        }
        assert!(shape_line(&text, "U").contains(r#"isExpanded="true""#), "{said}: {text}");
        let outside = text.replace(inside, "");
        assert_eq!(["<bpmn:startEvent ", "<bpmn:endEvent "].map(|tag| outside.matches(tag).count()), [1, 1], "{said}: {text}");
        let mut again = open(&text);
        assert_open(&mut again, said);
        assert_eq!(saved(&mut again), text, "{said}: a second save gives the same file");
    }
}

/// Case 1: the data of the steps goes into the sub-process with them.
#[test]
fn the_data_of_the_steps_is_in_the_sub_process_with_them() {
    let task = r#"<userTask id="I" name="Look up"/>"#;
    let with_data = r#"<userTask id="I" name="Look up"><property id="p1"/><dataInputAssociation id="in"><sourceRef>R</sourceRef><targetRef>p1</targetRef></dataInputAssociation></userTask><dataObject id="O"/><dataObjectReference id="R" name="Order" dataObjectRef="O"/>"#;
    let shapes = r#"<bpmndi:BPMNShape id="sR" bpmnElement="R"><dc:Bounds x="320" y="230" width="36" height="40"/></bpmndi:BPMNShape><bpmndi:BPMNEdge id="ein" bpmnElement="in"><di:waypoint x="338" y="230"/><di:waypoint x="338" y="220"/></bpmndi:BPMNEdge></bpmndi:BPMNPlane>"#;
    for said in UNSAID {
        let mut o = open(&sample(said).replace(task, with_data).replace("</bpmndi:BPMNPlane>", shapes));
        assert_eq!(held_by(&mut o, "U"), set(["S2", "I", "E2", "G1", "G2", "R", "in"]), "{said}");
        let text = saved(&mut o);
        let inside = element(&text, "bpmn:subProcess", "U");
        for of in [r#"id="R""#, r#"id="O""#, r#"id="in""#] {
            assert!(inside.contains(of), "{said} {of}: {text}");
        }
    }
}

/// Case 2: the steps stand beyond the box of the closed sub-process. They are its members, nothing moves and nothing gets another size.
#[test]
fn a_box_too_small_for_its_steps_holds_them_all_the_same_and_nothing_moves() {
    let said_open = open(&sample(SAID_OPEN).replace(BIG, SMALL));
    for said in UNSAID {
        let mut o = open(&sample(said).replace(BIG, SMALL));
        assert_open(&mut o, said);
        assert_eq!(o.classes(), said_open.classes(), "{said}: nothing more is told");
        assert_eq!(places(&o), places(&said_open), "{said}");
        assert_all_near(said, &o.nums("U", ["Width", "Height"]), &[100.0 / 96.0, 80.0 / 96.0]);
        assert_eq!(o.user("U", "DiaCraftContainerResize"), "0", "{said}: no edit of a member sizes it");
        let mut far = open(&sample(said).replace(BIG, SMALL).replace(r#"<dc:Bounds x="300" y="140" width="100" height="80"/>"#, FAR));
        assert_eq!(held_by(&mut far, "U"), set(HELD), "{said}: a step far from the box");
        let was = places(&o);
        let sub_process = o.of("U");
        run(&mut o.s, "shape.move", json!({"ids": [sub_process], "dx": 0.5, "dy": 0.5}));
        for (of, [x, y, ..]) in ["S2", "I", "E2"].into_iter().zip(&was[3..]) {
            assert_all_near(of, &o.nums(of, ["PinX", "PinY"]), &[x + 0.5, y + 0.5]);
        }
    }
}

/// Steps on a diagram of their own leave the sub-process closed, leading to it; a line of it and an event on its own edge that the file puts into it leave it closed too.
#[test]
fn a_sub_process_that_draws_no_step_of_its_own_stays_closed() {
    let steps_at = SAMPLE.find(r#"<bpmndi:BPMNShape id="sS2""#).unwrap();
    let steps_to = SAMPLE.find("</bpmndi:BPMNPlane>").unwrap();
    let own = format!(
        r#"<bpmndi:BPMNDiagram id="DI2" name="Inner"><bpmndi:BPMNPlane id="PL2" bpmnElement="U">{}</bpmndi:BPMNPlane></bpmndi:BPMNDiagram></definitions>"#,
        &SAMPLE[steps_at..steps_to]
    );
    let text = sample("").replace(&SAMPLE[steps_at..steps_to], "").replace("</definitions>", &own);
    let mut o = open(&text);
    assert_eq!(o.master(o.of("U")), "Sub-Process", "{text}");
    assert_eq!(links(&mut o), [led("Page-1", "U", "Inner")]);
    assert_eq!(o.try_of("I"), None);

    let model = r#"<bpmn:process id="p"><bpmn:subProcess id="U"><bpmn:boundaryEvent id="b" attachedToRef="U"><bpmn:timerEventDefinition/></bpmn:boundaryEvent><bpmn:property id="x"/>
        <bpmn:dataInputAssociation id="in"><bpmn:sourceRef>R</bpmn:sourceRef><bpmn:targetRef>x</bpmn:targetRef></bpmn:dataInputAssociation></bpmn:subProcess>
        <bpmn:dataObjectReference id="R"/></bpmn:process>"#;
    let shapes = [
        shape("U", [100.0, 80.0, 100.0, 80.0]),
        shape("R", [300.0, 80.0, 36.0, 40.0]),
        shape("b", [132.0, 142.0, 36.0, 36.0]),
        edge("in", &[(300.0, 100.0), (200.0, 100.0)]),
    ];
    let o = open(&defs(&format!("{model}{}", diagram(&shapes.concat()))));
    assert_eq!(o.master(o.of("U")), "Sub-Process");
}

/// A start event on the edge of its own sub-process is one of its steps: with nothing else drawn the sub-process opens, and the save writes the event inside it.
#[test]
fn a_start_event_on_the_edge_of_a_closed_sub_process_opens_it_and_is_saved_inside() {
    let model = r#"<bpmn:process id="p"><bpmn:subProcess id="U"><bpmn:startEvent id="in"/></bpmn:subProcess></bpmn:process>"#;
    let shapes = [shape_with("U", [100.0, 80.0, 100.0, 80.0], r#"isExpanded="false""#), shape("in", [82.0, 102.0, 36.0, 36.0])];
    let mut o = open(&defs(&format!("{model}{}", diagram(&shapes.concat()))));
    assert_eq!(o.master(o.of("U")), "Expanded Sub-Process");
    let text = saved(&mut o);
    assert!(element(&text, "bpmn:subProcess", "U").contains(r#"id="in""#), "{text}");
}

/// Case 3: the outer one does not say, the inner one is closed and its steps are on a diagram of its own.
#[test]
fn a_sub_process_that_is_said_closed_inside_one_that_is_not_said_stays_closed() {
    let model = r#"<bpmn:process id="p"><bpmn:startEvent id="S"/><bpmn:sequenceFlow id="f" sourceRef="S" targetRef="O"/><bpmn:subProcess id="O"><bpmn:startEvent id="os"/>
        <bpmn:sequenceFlow id="g" sourceRef="os" targetRef="N"/><bpmn:subProcess id="N"><bpmn:task id="deep"/></bpmn:subProcess></bpmn:subProcess></bpmn:process>"#;
    let main = [
        shape("S", [0.0, 100.0, 36.0, 36.0]),
        shape("O", [100.0, 40.0, 400.0, 200.0]),
        shape("os", [120.0, 100.0, 36.0, 36.0]),
        shape_with("N", [220.0, 80.0, 100.0, 80.0], r#"isExpanded="false""#),
        edge("f", &[(36.0, 118.0), (100.0, 118.0)]),
        edge("g", &[(156.0, 118.0), (220.0, 118.0)]),
    ];
    let own = diagram_of("N", r#"name="Inner""#, &shape("deep", [0.0, 0.0, 100.0, 80.0]));
    let mut o = open(&defs(&format!("{model}{}{own}", diagram_of("p", r#"name="Main""#, &main.concat()))));
    assert_eq!(o.master(o.of("O")), "Expanded Sub-Process");
    assert_eq!(o.master(o.of("N")), "Sub-Process");
    assert_eq!(held_by(&mut o, "O"), set(["os", "N", "g"]));
    assert_eq!(links(&mut o), [led("Main", "N", "Inner")]);
    assert_eq!(o.try_of("deep"), None);
    let text = saved(&mut o);
    assert!(element(&text, "bpmn:subProcess", "N").contains(r#"id="deep""#), "{text}");
    assert!(shape_line(&text, "O").contains(r#"isExpanded="true""#), "{text}");
    assert!(shape_line(&text, "N").contains(r#"isExpanded="false""#), "{text}");
}

/// Case 4: an event on the edge of the sub-process, a message flow that ends at a step in it and an association from outside.
#[test]
fn what_comes_to_a_sub_process_from_outside_comes_to_its_steps() {
    let model = r#"<bpmn:collaboration id="col"><bpmn:participant id="P1" processRef="p"/><bpmn:participant id="P2" processRef="q"/>
        <bpmn:messageFlow id="m" sourceRef="t" targetRef="I"/></bpmn:collaboration><bpmn:process id="p"><bpmn:subProcess id="U"><bpmn:startEvent id="S2"/>
        <bpmn:sequenceFlow id="G1" sourceRef="S2" targetRef="I"/><bpmn:task id="I"/><bpmn:sequenceFlow id="G2" sourceRef="I" targetRef="E2"/><bpmn:endEvent id="E2"/></bpmn:subProcess>
        <bpmn:boundaryEvent id="b" attachedToRef="U"><bpmn:timerEventDefinition/></bpmn:boundaryEvent><bpmn:textAnnotation id="n"><bpmn:text>Why</bpmn:text></bpmn:textAnnotation>
        <bpmn:association id="as" sourceRef="n" targetRef="I"/></bpmn:process><bpmn:process id="q"><bpmn:task id="t"/></bpmn:process>"#;
    let shapes = [
        shape_with("P1", [0.0, 0.0, 700.0, 400.0], r#"isHorizontal="true""#),
        shape_with("P2", [0.0, 500.0, 700.0, 150.0], r#"isHorizontal="true""#),
        shape("U", [100.0, 80.0, 340.0, 200.0]),
        shape("S2", [120.0, 162.0, 36.0, 36.0]),
        shape("I", [200.0, 140.0, 100.0, 80.0]),
        shape("E2", [350.0, 162.0, 36.0, 36.0]),
        shape("b", [180.0, 262.0, 36.0, 36.0]),
        shape("n", [550.0, 40.0, 100.0, 40.0]),
        shape("t", [200.0, 540.0, 100.0, 80.0]),
        edge("G1", &[(156.0, 180.0), (200.0, 180.0)]),
        edge("G2", &[(300.0, 180.0), (350.0, 180.0)]),
        edge("m", &[(250.0, 540.0), (250.0, 220.0)]),
        edge("as", &[(550.0, 60.0), (300.0, 160.0)]),
    ];
    let mut o = open(&defs(&format!("{model}{}", diagram_of("col", "", &shapes.concat()))));
    assert_eq!(o.master(o.of("U")), "Expanded Sub-Process");
    assert_eq!(held_by(&mut o, "U"), set(["S2", "I", "E2", "G1", "G2", "b"]));
    assert_eq!(o.noted("bpmn_boundary_unattached").0, 0);
    assert_eq!((o.ends("m"), o.ends("as")), (o.whole("t", "I"), o.whole("n", "I")));
    let text = saved(&mut o);
    let inside = element(&text, "bpmn:subProcess", "U");
    assert!([r#"id="I""#, r#"id="G1""#].iter().all(|of| inside.contains(of)) && !inside.contains(r#"id="b""#), "{text}");
    assert!(text.contains(r#"attachedToRef="U""#), "{text}");
    let mut again = open(&text);
    assert_eq!(held_by(&mut again, "U"), set(["S2", "I", "E2", "G1", "G2", "b"]));
    assert_eq!((again.ends("m"), again.ends("as")), (again.whole("t", "I"), again.whole("n", "I")));
}

/// Case 5: a save into the file it came from writes what a save as a new file writes, and what another program has on a step is in both as it came.
#[test]
fn a_save_into_the_file_it_came_from_is_the_save_as_a_new_file() {
    let task = r#"<userTask id="I" name="Look up"/>"#;
    let other = r#"<userTask id="I" name="Look up"><extensionElements><acme:form xmlns:acme="urn:acme" key="look">kept as it was</acme:form></extensionElements></userTask>"#;
    for said in UNSAID {
        let dir = Dir::new();
        let source = dir.write("in.bpmn", sample(said).replace(task, other).as_bytes());
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": source}));
        run(&mut s, "file.save_as", json!({"path": source}));
        let into = String::from_utf8(dir.read("in.bpmn")).unwrap();
        run(&mut s, "file.save_as", json!({"path": dir.path("new.bpmn")}));
        assert_eq!(String::from_utf8(dir.read("new.bpmn")).unwrap(), into, "{said}");
        let inside = element(&into, "bpmn:subProcess", "U");
        // The writer says the prefix once, on the root.
        assert!(inside.contains(r#"<acme:form key="look">kept as it was</acme:form>"#), "{said}: {into}");
        assert!(into.contains(r#"xmlns:acme="urn:acme""#), "{said}: {into}");
        run(&mut s, "file.save_as", json!({"path": source}));
        assert_eq!(String::from_utf8(dir.read("in.bpmn")).unwrap(), into, "{said}: a second save into it");
    }
}

/// The cell in `column` of the row of the element `name` in the table of elements of a run.
fn of_element(told: &Value, name: &str, column: &str) -> Value {
    let table = told["tables"].as_array().unwrap().iter().find(|table| table["name"] == "Elements").unwrap();
    let at = table["columns"].as_array().unwrap().iter().position(|words| words == column).unwrap_or_else(|| panic!("no {column} in {table}"));
    let row = table["rows"].as_array().unwrap().iter().find(|cells| cells[0] == name).unwrap_or_else(|| panic!("no row {name} in {table}"));
    row[at].clone()
}

/// Case 7: the report and the simulation count one process with one start, and the sub-process with its steps.
#[test]
fn the_report_and_the_simulation_count_one_start_and_the_steps_of_the_sub_process() {
    let named = sample("")
        .replace(r#"<startEvent id="S"/>"#, r#"<startEvent id="S" name="In"/>"#)
        .replace(r#"<startEvent id="S2"/>"#, r#"<startEvent id="S2" name="Begin"/>"#)
        .replace(r#"<endEvent id="E2"/>"#, r#"<endEvent id="E2" name="Looked"/>"#)
        .replace(r#"<endEvent id="E"/>"#, r#"<endEvent id="E" name="Out"/>"#);
    let mut o = open(&named);
    let made = process_doc::build(o.doc(), None, &Options::default(), &Words::default()).unwrap();
    let numbered: Vec<String> = Outline::of(&made.report).entries().iter().skip(1).map(|entry| format!("{} {}", entry.number, entry.text)).collect();
    assert_eq!(numbered, ["1.1 In", "1.2 Check order", "1.2.1 Begin", "1.2.2 Look up", "1.2.3 Looked", "1.3 Out"]);
    let start = o.of("S");
    run(&mut o.s, "simulation.set", json!({"page": 1, "ids": [start], "arrivals": 10}));
    let told = run(&mut o.s, "simulation.run", json!({}));
    assert_eq!((&told["created"], &told["completed"]), (&json!(10), &json!(10)), "{told}");
    for name in ["In", "Check order", "Begin", "Look up", "Looked"] {
        assert_eq!(of_element(&told, name, "Tokens completed"), json!(10), "{name}: {told}");
    }
}
