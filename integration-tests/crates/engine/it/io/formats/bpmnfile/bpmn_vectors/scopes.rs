//! What an expanded sub-process of a file holds is in it: its steps, its data, its notes and the flows between them are members of its shape, wherever the diagram draws them.

use std::collections::BTreeSet;

use super::*;

/// A sub-process `S` with two steps, a flow, a note on the first step and a data object, and after it the step `C`.
const HELD: &str = r#"<bpmn:subProcess id="S" name="Handle"><bpmn:task id="A" name="Look"/><bpmn:task id="B" name="Sign"/><bpmn:sequenceFlow id="f" sourceRef="A" targetRef="B"/>
    <bpmn:dataObjectReference id="D" name="Order"/><bpmn:textAnnotation id="N"><bpmn:text>Both</bpmn:text></bpmn:textAnnotation>
    <bpmn:association id="n" sourceRef="N" targetRef="A"/></bpmn:subProcess><bpmn:task id="C" name="Pay"/><bpmn:sequenceFlow id="g" sourceRef="S" targetRef="C"/>"#;

/// Where the shapes of [`HELD`] stand, in units of the file.
const PLACES: [(&str, [f64; 4]); 6] = [
    ("S", [100.0, 100.0, 500.0, 300.0]),
    ("A", [140.0, 200.0, 100.0, 80.0]),
    ("B", [300.0, 200.0, 100.0, 80.0]),
    ("D", [450.0, 220.0, 40.0, 50.0]),
    ("N", [140.0, 120.0, 100.0, 40.0]),
    ("C", [700.0, 200.0, 100.0, 80.0]),
];

/// How deep sub-processes stand in one another at most.
const DEEPEST: usize = 32;

fn open_shape(of: &str, bounds: [f64; 4]) -> String {
    shape_with(of, bounds, r#"isExpanded="true""#)
}

/// The shapes and the edges of [`HELD`], with `more` in the plane before them.
fn plane(more: &str) -> String {
    let shapes: String = PLACES.iter().map(|(of, bounds)| if *of == "S" { open_shape(of, *bounds) } else { shape(of, *bounds) }).collect();
    let edges =
        [edge("f", &[(240.0, 240.0), (300.0, 240.0)]), edge("n", &[(190.0, 160.0), (190.0, 200.0)]), edge("g", &[(600.0, 240.0), (700.0, 240.0)])];
    format!("{more}{shapes}{}", edges.concat())
}

/// [`HELD`] on a page without a pool.
fn free() -> String {
    defs(&format!(r#"<bpmn:process id="p">{HELD}</bpmn:process>{}"#, diagram(&plane(""))))
}

/// [`HELD`] in the one lane `L` of the pool `P`.
fn in_a_lane() -> String {
    let lanes = r#"<bpmn:laneSet><bpmn:lane id="L" name="Desk"><bpmn:flowNodeRef>S</bpmn:flowNodeRef><bpmn:flowNodeRef>C</bpmn:flowNodeRef></bpmn:lane></bpmn:laneSet>"#;
    let model = format!(
        r#"<bpmn:collaboration id="col"><bpmn:participant id="P" name="Shop" processRef="p"/></bpmn:collaboration><bpmn:process id="p">{lanes}{HELD}</bpmn:process>"#
    );
    let pool = [shape("P", [20.0, 50.0, 900.0, 400.0]), shape("L", [50.0, 50.0, 870.0, 400.0])].concat();
    defs(&format!("{model}{}", diagram_of("col", "", &plane(&pool))))
}

/// The elements whose shapes are members of the shape of `of`, by their ids in the file.
pub(super) fn held_by(o: &mut Opened, of: &str) -> BTreeSet<String> {
    let id = o.of(of);
    o.members(id.into()).into_iter().map(|member| o.data(u32::try_from(member).unwrap(), "BpmnId")).collect()
}

pub(super) fn set<const N: usize>(words: [&str; N]) -> BTreeSet<String> {
    strings(words).into()
}

/// The element of the sub-process that `bpmn.graph` says holds `of` on the first page, empty for none.
pub(super) fn scope(o: &mut Opened, of: &str) -> String {
    let id = o.of(of);
    let graph = run(&mut o.s, "bpmn.graph", json!({"page": 1}));
    let told = graph["elements"].as_array().unwrap().iter().find(|element| element["shape"] == id).unwrap_or_else(|| panic!("no {of} in {graph}"));
    told["scope"].as_u64().map(|holder| o.data(u32::try_from(holder).unwrap(), "BpmnId")).unwrap_or_default()
}

/// The pin of the shape of each of `of` from the pin of the shape of `from`.
fn beside(o: &Opened, from: &str, of: &[&str]) -> Vec<f64> {
    let [x, y] = o.nums(from, ["PinX", "PinY"]);
    of.iter().flat_map(|of| o.nums(of, ["PinX", "PinY"])).zip([x, y].into_iter().cycle()).map(|(at, pin)| at - pin).collect()
}

#[test]
fn what_an_expanded_sub_process_holds_is_a_member_of_it() {
    for (text, is_in_lane) in [(free(), false), (in_a_lane(), true)] {
        let mut o = open(&text);
        assert_eq!(held_by(&mut o, "S"), set(["A", "B", "D", "N", "f", "n"]));
        for of in ["A", "B", "D", "N"] {
            assert_eq!(scope(&mut o, of), "S", "{of}");
        }
        assert_eq!([scope(&mut o, "S"), scope(&mut o, "C")], ["", ""]);
        if is_in_lane {
            // The sub-process is in the lane, and what it holds only through it. A flow is in each container that holds both its ends.
            assert_eq!(held_by(&mut o, "L"), set(["S", "C", "f", "g", "n"]));
        }
        assert_eq!(o.classes(), ["bpmn_units_used"], "nothing is missing");
        o.doc().validate().unwrap();
    }
}

/// The ties move nothing: each shape has the place and the size the file gives it, 96 units to the inch.
#[test]
fn a_member_stays_where_the_file_draws_it() {
    for text in [free(), in_a_lane()] {
        let o = open(&text);
        let [left, top, wide, high] = PLACES[0].1;
        for (of, [x, y, w, h]) in PLACES {
            assert_all_near(of, &o.nums(of, ["Width", "Height"]), &[w / 96.0, h / 96.0]);
            // The page's y runs up, and the file's down.
            let (dx, dy) = (x + w / 2.0 - left - wide / 2.0, y + h / 2.0 - top - high / 2.0);
            assert_all_near(of, &beside(&o, "S", &[of]), &[dx / 96.0, -dy / 96.0]);
        }
        assert_eq!((o.ends("f"), o.ends("n"), o.ends("g")), (o.whole("A", "B"), o.whole("N", "A"), o.whole("S", "C")));
    }
}

/// A move, a copy and a delete of the sub-process take what it holds, and one step takes each back.
#[test]
fn what_a_sub_process_holds_goes_with_it() {
    for text in [free(), in_a_lane()] {
        let mut o = open(&text);
        let of_all = ["A", "B", "D", "N"];
        let (sub_process, shapes) = (o.of("S"), o.page_shapes(0).len());
        let (was, from_it) = (o.nums("S", ["PinX", "PinY"]), beside(&o, "S", &of_all));

        run(&mut o.s, "shape.move", json!({"ids": [sub_process], "dx": 0.5, "dy": 0.25}));
        assert_all_near("moved", &o.nums("S", ["PinX", "PinY"]), &[was[0] + 0.5, was[1] + 0.25]);
        assert_all_near("what it holds", &beside(&o, "S", &of_all), &from_it);
        let ends = o.nums("f", ["BeginX", "EndX"]);
        assert_all_near("the flow in it", &ends, &[o.nums("A", ["PinX"])[0] + 50.0 / 96.0, o.nums("B", ["PinX"])[0] - 50.0 / 96.0]);
        run(&mut o.s, "edit.undo", json!({}));
        assert_all_near("one step back", &o.nums("S", ["PinX", "PinY"]), &was);
        assert_all_near("what it holds, back", &beside(&o, "S", &of_all), &from_it);

        let made = run(&mut o.s, "shape.duplicate", json!({"ids": [sub_process], "dx": 0.0, "dy": -10.0}));
        let copy = made["ids"][0].as_u64().unwrap();
        let copied: BTreeSet<String> = o.members(copy).into_iter().map(|id| o.data(u32::try_from(id).unwrap(), "BpmnName")).collect();
        assert!(copied.is_superset(&set(["Look", "Sign", "Order"])), "{copied:?}");
        assert_eq!((o.members(copy).len(), o.page_shapes(0).len()), (6, shapes + 7), "it, its four shapes and its two flows");
        run(&mut o.s, "edit.undo", json!({}));
        assert_eq!(o.page_shapes(0).len(), shapes);

        run(&mut o.s, "shape.delete", json!({"ids": [sub_process]}));
        assert!(["S", "A", "B", "D", "N", "f", "n"].iter().all(|of| o.try_of(of).is_none()) && o.try_of("C").is_some());
        run(&mut o.s, "edit.undo", json!({}));
        assert_eq!((o.page_shapes(0).len(), held_by(&mut o, "S")), (shapes, set(["A", "B", "D", "N", "f", "n"])));
    }
}

/// `depth` sub-processes in one another, `S0` the outermost, with the step `A` in the innermost. Each stands 10 units within the last.
fn nest(depth: usize) -> String {
    let opened: String = (0..depth).map(|at| format!(r#"<bpmn:subProcess id="S{at}" name="S{at}">"#)).collect();
    let model = format!(r#"<bpmn:process id="p">{opened}<bpmn:task id="A"/>{}</bpmn:process>"#, "</bpmn:subProcess>".repeat(depth));
    let shapes = (0..depth).map(|at| {
        let from = 10.0 * f64::from(u32::try_from(at).unwrap());
        open_shape(&format!("S{at}"), [from, from, 1_000.0 - 2.0 * from, 900.0 - 2.0 * from])
    });
    defs(&format!("{model}{}", diagram(&format!("{}{}", shapes.collect::<String>(), shape("A", [450.0, 410.0, 100.0, 80.0])))))
}

/// One sub-process in another, and as many as the reader takes: each holds the next and nothing more, and a move of the outermost takes all of them.
#[test]
fn sub_processes_in_one_another_hold_each_the_next() {
    for depth in [2, DEEPEST] {
        let mut o = open(&nest(depth));
        for at in 1..depth {
            assert_eq!(held_by(&mut o, &format!("S{}", at - 1)), set([&format!("S{at}")]), "{depth} levels");
        }
        let innermost = format!("S{}", depth - 1);
        assert_eq!((held_by(&mut o, &innermost), scope(&mut o, "A")), (set(["A"]), innermost.clone()));
        let from_it = beside(&o, "S0", &["A", &innermost]);
        let outermost = o.of("S0");
        run(&mut o.s, "shape.move", json!({"ids": [outermost], "dx": 1.0, "dy": 0.5}));
        assert_all_near("all go along", &beside(&o, "S0", &["A", &innermost]), &from_it);
        assert_eq!(o.s.history().unwrap().undo_len(), 1);
        assert_eq!(o.noted("bpmn_not_carried").0, 0);
        o.doc().validate().unwrap();
    }
}

/// Sub-processes in one another, each with a flow of its own, and a flow out of the inner one: a flow is in what holds both its ends, at any depth.
#[test]
fn a_flow_is_in_each_sub_process_that_holds_both_its_ends() {
    let model = r#"<bpmn:process id="p"><bpmn:subProcess id="S"><bpmn:task id="A"/><bpmn:subProcess id="T"><bpmn:task id="B"/><bpmn:task id="C"/>
        <bpmn:sequenceFlow id="in" sourceRef="B" targetRef="C"/></bpmn:subProcess><bpmn:sequenceFlow id="to" sourceRef="A" targetRef="T"/></bpmn:subProcess>
        <bpmn:task id="D"/><bpmn:association id="out" sourceRef="B" targetRef="D"/></bpmn:process>"#;
    let shapes = [
        open_shape("S", [0.0, 0.0, 700.0, 300.0]),
        shape("A", [20.0, 110.0, 100.0, 80.0]),
        open_shape("T", [200.0, 20.0, 480.0, 260.0]),
        shape("B", [240.0, 110.0, 100.0, 80.0]),
        shape("C", [500.0, 110.0, 100.0, 80.0]),
        shape("D", [800.0, 110.0, 100.0, 80.0]),
        edge("in", &[(340.0, 150.0), (500.0, 150.0)]),
        edge("to", &[(120.0, 150.0), (200.0, 150.0)]),
        edge("out", &[(290.0, 190.0), (290.0, 400.0), (850.0, 400.0), (850.0, 190.0)]),
    ];
    let mut o = open(&defs(&format!("{model}{}", diagram(&shapes.concat()))));
    assert_eq!(held_by(&mut o, "S"), set(["A", "T", "to", "in"]));
    assert_eq!(held_by(&mut o, "T"), set(["B", "C", "in"]));
}

/// The model says what a sub-process holds and the place on the page does not: a step drawn outside its box is in it, and one drawn within it that the model has beside it is not.
#[test]
fn the_model_says_what_a_sub_process_holds_and_the_place_does_not() {
    let model = r#"<bpmn:process id="p"><bpmn:subProcess id="S"><bpmn:task id="far"/></bpmn:subProcess><bpmn:task id="over"/></bpmn:process>"#;
    let shapes = [open_shape("S", [0.0, 0.0, 300.0, 200.0]), shape("far", [500.0, 300.0, 100.0, 80.0]), shape("over", [100.0, 60.0, 100.0, 80.0])];
    let mut o = open(&defs(&format!("{model}{}", diagram(&shapes.concat()))));
    assert_eq!(held_by(&mut o, "S"), set(["far"]));
    assert_eq!([scope(&mut o, "far"), scope(&mut o, "over")], ["S", ""]);
    let (was, box_was) = (beside(&o, "S", &["far"]), o.nums("S", ["Width", "Height"]));
    assert_all_near("the box is the file's", &box_was, &[300.0 / 96.0, 200.0 / 96.0]);
    let sub_process = o.of("S");
    run(&mut o.s, "shape.move", json!({"ids": [sub_process], "dx": 0.5, "dy": 0.5}));
    assert_all_near("it goes along", &beside(&o, "S", &["far"]), &was);
}

/// Two diagrams show one step: in the one its sub-process is open round it, and the other is the page of what the sub-process holds.
#[test]
fn a_step_is_in_its_sub_process_where_a_page_shows_that_open_and_in_nothing_on_a_page_of_its_own() {
    let model = r#"<bpmn:process id="p"><bpmn:subProcess id="S"><bpmn:task id="A"/></bpmn:subProcess></bpmn:process>"#;
    let within = [open_shape("S", [0.0, 0.0, 300.0, 200.0]), shape("A", [100.0, 60.0, 100.0, 80.0])].concat();
    let alone = shape("A", [0.0, 0.0, 100.0, 80.0]);
    let mut o = open(&defs(&format!("{model}{}{}", diagram(&within), diagram_of("S", "", &alone))));
    assert_eq!((held_by(&mut o, "S"), scope(&mut o, "A")), (set(["A"]), "S".to_owned()));
    let page = o.doc().pages.get(1).unwrap().id;
    let graph = run(&mut o.s, "bpmn.graph", json!({"page": page}));
    let told = graph["elements"].as_array().unwrap();
    assert_eq!((told.len(), &told[0]["scope"]), (1, &Value::Null), "{graph}");
}

/// A sub-process that a page does not show holds nothing there: what it has inside is in the next one round it, or in the lane. One that is drawn closed holds what the page shows of it, and one
/// that the page shows nothing of holds nothing.
#[test]
fn a_step_of_a_sub_process_that_is_not_drawn_open_is_in_what_is_round_that() {
    let model = r#"<bpmn:process id="p"><bpmn:subProcess id="S"><bpmn:subProcess id="T"><bpmn:task id="A"/></bpmn:subProcess></bpmn:subProcess></bpmn:process>"#;
    let step = shape("A", [100.0, 60.0, 100.0, 80.0]);
    let outer = open_shape("S", [0.0, 0.0, 400.0, 300.0]);
    let mut o = open(&defs(&format!("{model}{}", diagram(&format!("{outer}{step}")))));
    assert_eq!((held_by(&mut o, "S"), scope(&mut o, "A")), (set(["A"]), "S".to_owned()));

    let closed = shape_with("T", [500.0, 60.0, 100.0, 80.0], r#"isExpanded="false""#);
    let mut o = open(&defs(&format!("{model}{}", diagram(&format!("{outer}{closed}{step}")))));
    assert_eq!((held_by(&mut o, "S"), held_by(&mut o, "T"), scope(&mut o, "A")), (set(["T"]), set(["A"]), "T".to_owned()));

    let mut o = open(&defs(&format!("{model}{}", diagram(&format!("{outer}{closed}")))));
    let inner = o.of("T");
    let told = run(&mut o.s, "container.info", json!({"page": 1, "ids": [inner]}));
    assert_eq!((held_by(&mut o, "S"), o.master(inner)), (set(["T"]), "Sub-Process".to_owned()));
    assert_eq!(told["containers"][0]["members"], Value::Null, "a closed one is no container: {told}");

    let text = in_a_lane().replace(&open_shape("S", PLACES[0].1), "");
    let mut o = open(&text);
    let mut lane = held_by(&mut o, "L");
    lane.retain(|of| ["A", "B", "C", "D", "N"].contains(&of.as_str()));
    assert_eq!(lane, set(["A", "B", "C", "D", "N"]));
    assert_eq!(scope(&mut o, "A"), "");
}

/// An event on the edge of an expanded sub-process is a member of that one by its edge and of no other sub-process by itself. One on a step in it is a member of what holds the step.
#[test]
fn an_event_on_an_edge_keeps_its_own_tie() {
    let model = r#"<bpmn:process id="p"><bpmn:subProcess id="S"><bpmn:subProcess id="T"><bpmn:task id="A"/><bpmn:boundaryEvent id="low" attachedToRef="A"><bpmn:timerEventDefinition/></bpmn:boundaryEvent></bpmn:subProcess>
        <bpmn:boundaryEvent id="wide" attachedToRef="T"><bpmn:errorEventDefinition/></bpmn:boundaryEvent></bpmn:subProcess></bpmn:process>"#;
    let shapes = [
        open_shape("S", [0.0, 0.0, 600.0, 400.0]),
        open_shape("T", [100.0, 60.0, 400.0, 250.0]),
        shape("A", [200.0, 120.0, 100.0, 80.0]),
        shape("low", [232.0, 182.0, 36.0, 36.0]),
        shape("wide", [282.0, 292.0, 36.0, 36.0]),
    ];
    let mut o = open(&defs(&format!("{model}{}", diagram(&shapes.concat()))));
    assert_eq!(held_by(&mut o, "S"), set(["T"]));
    assert_eq!(held_by(&mut o, "T"), set(["A", "low", "wide"]));
    assert_eq!(o.noted("bpmn_boundary_unattached").0, 0);
    let from_it = beside(&o, "S", &["low", "wide"]);
    let sub_process = o.of("S");
    run(&mut o.s, "shape.move", json!({"ids": [sub_process], "dx": 0.5, "dy": 0.5}));
    assert_all_near("the events go along", &beside(&o, "S", &["low", "wide"]), &from_it);
}
