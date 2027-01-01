//! What an association of a drawing is in the file: data that goes into a step or comes out of it, or an association, and where each stands.

use super::*;
use crate::io::formats::bpmnfile::round::journey::Journey;

const KINDS: [Kind; 16] = [
    ("task", &[], [Is::In, Is::Out]),
    ("sub-process", &[], [Is::In, Is::Out]),
    ("expanded-sub-process", &[], [Is::In, Is::Out]),
    ("call-activity", &[], [Is::In, Is::Out]),
    ("start-event", &[], [Is::Association, Is::Out]),
    ("intermediate-event", &[("BpmnTriggerOrResult", "Timer")], [Is::Association, Is::Out]),
    ("intermediate-event", &[], [Is::In, Is::Association]),
    ("intermediate-event", &[("BpmnEventType", "Intermediate (Throwing)"), ("BpmnTriggerOrResult", "Message")], [Is::In, Is::Association]),
    ("end-event", &[], [Is::In, Is::Association]),
    ("gateway", &[], [Is::Association; 2]),
    ("data-object", &[], [Is::Association; 2]),
    ("data-store", &[], [Is::Association; 2]),
    ("message", &[], [Is::Association; 2]),
    ("text-annotation", &[], [Is::Association; 2]),
    ("group", &[], [Is::Association; 2]),
    ("pool", &[], [Is::Association; 2]),
];

/// What the element of the file is that the association of a row stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Is {
    /// A data association into the element at the other end of the data.
    In,
    /// A data association out of it.
    Out,
    Association,
}

/// A kind of element that an association can be drawn to: the master, the rows that make the kind of it, and what an association with one arrowhead is from data to it and from it to data.
type Kind = (&'static str, &'static [(&'static str, &'static str)], [Is; 2]);

fn flow_id(shape: u32) -> String {
    format!("flow_1_{shape}")
}

/// Draws an association by hand between two shapes of any kind, for a command glues no line to the whole of a lane, a pool or a group.
fn associate(d: &mut Drawing, [from, to]: [u32; 2], direction: &str) -> u32 {
    let flow = d.line(1, "association", "", [Value::Null, Value::Null]);
    d.set(1, flow, "BpmnDirection", direction);
    d.by_hand(|doc| {
        glue(doc, 1, (flow, "BeginX"), (from, "PinX"));
        glue(doc, 1, (flow, "EndX"), (to, "PinX"));
    });
    flow
}

/// The id of the element of the file whose shape is `shape`, whatever its kind is.
fn id_of(out: &Out, shape: u32) -> String {
    let ending = format!("_1_{shape}");
    let mut model = out.root.elements().filter(|el| !el.is("BPMNDiagram")).flat_map(everything).filter_map(|el| el.attr("id"));
    model.find(|id| id.ends_with(&ending) && !id.starts_with("process")).unwrap_or_else(|| panic!("no shape {shape} in {:?}", out.root)).to_owned()
}

/// Compares what the association `flow` is in the file with `is`. `step` is the shape at the other end of the data.
fn assert_is(out: &Out, flow: u32, is: Is, (ends_at, step): ([u32; 2], u32), direction: &str, what: &str) {
    let el = out.with_id(&flow_id(flow));
    let port = format!("{}_port", flow_id(flow));
    let [from, to] = ends_at.map(|shape| id_of(out, shape));
    match is {
        Is::In => assert_eq!((el.local(), ends(el)), ("dataInputAssociation", [from, port]), "{what}"),
        Is::Out => assert_eq!((el.local(), ends(el)), ("dataOutputAssociation", [port, to]), "{what}"),
        Is::Association => {
            assert_eq!((el.local(), ends(el), el.attr("associationDirection")), ("association", [from, to], Some(direction)), "{what}");
            return;
        }
    }
    assert_eq!(out.holder(&flow_id(flow)).attr("id"), Some(id_of(out, step).as_str()), "{what}: the step holds it");
}

/// Every kind of element at the one end and data at the other, both ways and with each direction.
#[test]
fn an_association_with_one_arrowhead_brings_data_where_bpmn_has_it() {
    let mut d = Drawing::new();
    let data = d.drop(1, "data-object", "Order");
    let mut drawn = Vec::new();
    for (at, (master, rows, one)) in KINDS.into_iter().enumerate() {
        let other = d.drop_at(1, master, "", [-20.0, 10.0 * f64::from(u32::try_from(at).unwrap())]);
        for (row, word) in rows {
            d.say(1, other, row, word);
        }
        for direction in ["None", "One", "Both"] {
            for (ends_at, one) in [[data, other], [other, data]].into_iter().zip(one) {
                let is = if direction == "One" { one } else { Is::Association };
                drawn.push((associate(&mut d, ends_at, direction), is, (ends_at, other), direction, format!("{master} {rows:?} {direction} {is:?}")));
            }
        }
    }
    let out = d.export();
    assert_eq!(out.classes(), [""; 0]);
    for (flow, is, ends_at, direction, what) in &drawn {
        assert_is(&out, *flow, *is, *ends_at, direction, what);
    }
}

/// An association between two steps is an association, whatever its direction.
#[test]
fn an_association_without_data_is_an_association() {
    let mut d = Drawing::new();
    let steps = ["T", "U"].map(|name| d.drop(1, "task", name));
    let flows = ["None", "One", "Both"].map(|direction| (associate(&mut d, steps, direction), direction));
    let out = d.export();
    for (flow, direction) in flows {
        assert_is(&out, flow, Is::Association, (steps, steps[0]), direction, direction);
    }
    assert!(out.all("ioSpecification").is_empty());
}

/// An association stands in what holds both its ends, and in the collaboration when they are in two processes or one of them is a pool or a message.
#[test]
fn an_association_stands_with_its_ends_or_between_the_pools() {
    let mut d = Drawing::new();
    let (shop, desk) = d.pool(1, "Shop", 16.0);
    d.write(1, desk, "Desk");
    let (bank, till) = d.pool(1, "Bank", 6.0);
    let [here, beside] = ["T", "V"].map(|name| d.put(1, desk, "task", name));
    let there = d.drop(1, "task", "U");
    let (note, message) = (d.drop(1, "text-annotation", "Mind this"), d.drop(1, "message", "Invoice"));
    let cases = [
        ([here, beside], "process"),
        ([note, there], "process"),
        ([here, there], "collaboration"),
        ([note, shop], "collaboration"),
        ([bank, note], "collaboration"),
        ([message, there], "collaboration"),
        ([desk, here], "process"),
    ];
    let drawn = cases.map(|(ends_at, holder)| (associate(&mut d, ends_at, "None"), ends_at, holder));
    let on_the_till = associate(&mut d, [note, till], "None");
    let out = d.export();
    for (flow, ends_at, holder) in drawn {
        assert_is(&out, flow, Is::Association, (ends_at, here), "None", holder);
        assert_eq!(out.holder(&flow_id(flow)).local(), holder, "{ends_at:?}");
    }
    // The lane of a black box is not in the file, so its pool is the end.
    assert_is(&out, on_the_till, Is::Association, ([note, bank], here), "None", "a lane that is not written");
    assert_eq!(out.classes(), [""; 0]);
}

/// An association may end on a flow and on another association, one that is drawn after it too.
#[test]
fn an_association_may_end_on_a_flow() {
    let mut d = Drawing::new();
    let [t, u] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let [first, second] = ["One", "Two"].map(|text| d.drop(1, "text-annotation", text));
    let flow = d.flow(1, "sequence-flow", "", [t, u]);
    let early = d.line(1, "association", "", [json!({"id": first}), Value::Null]);
    let late = d.line(1, "association", "", [json!({"id": second}), json!({"id": flow, "point": 0})]);
    run(&mut d.s, "connector.reconnect", json!({"page": 1, "id": early, "end": "end", "target": {"id": late, "point": 0}}));
    let out = d.export();
    assert_is(&out, late, Is::Association, ([second, flow], t), "None", "on a flow");
    assert_is(&out, early, Is::Association, ([first, late], t), "None", "on an association");
    assert_eq!(out.classes(), [""; 0]);
}

/// Associations that end on each other in a ring have no end that the file holds.
#[test]
fn associations_that_end_on_each_other_are_left_out() {
    let mut d = Drawing::new();
    let task = d.drop(1, "task", "T");
    let ring = [0, 1].map(|_| d.line(1, "association", "ring", [json!({"id": task}), Value::Null]));
    let itself = d.line(1, "association", "itself", [json!({"id": task}), Value::Null]);
    d.by_hand(|doc| {
        for (from, to) in [(ring[0], ring[1]), (ring[1], ring[0]), (itself, itself)] {
            glue(doc, 1, (from, "EndX"), (to, "PinX"));
        }
    });
    let out = d.export();
    assert!(out.all("association").is_empty());
    out.assert_noted("bpmn_write_flows_left_out", 3, &["ring", "ring", "itself"]);
}

/// Data on a sequence flow comes out of its source and goes into its target, and the line is one edge that names no element.
#[test]
fn v10_data_on_a_flow_is_two_data_associations() {
    for starts_at_the_flow in [false, true] {
        let mut d = Drawing::new();
        let [t, u] = ["T", "U"].map(|name| d.drop(1, "task", name));
        let data = d.drop(1, "data-object", "D");
        let flow = d.flow(1, "sequence-flow", "", [t, u]);
        let mut ends_at = [json!({"id": data}), json!({"id": flow, "point": 0})];
        if starts_at_the_flow {
            ends_at.reverse();
        }
        let line = d.line(1, "data-association", "paper", ends_at);
        let out = d.export();

        let (output, input) = (format!("{}_output", flow_id(line)), format!("{}_input", flow_id(line)));
        let [t, u, data] = [t, u, data].map(|shape| id_of(&out, shape));
        let (comes, goes) = (out.with_id(&output), out.with_id(&input));
        assert_eq!((comes.local(), ends(comes)), ("dataOutputAssociation", [format!("{output}_port"), data.clone()]));
        assert_eq!((goes.local(), ends(goes)), ("dataInputAssociation", [data.clone(), format!("{input}_port")]));
        assert_eq!([&output, &input].map(|id| out.holder(id).attr("id").unwrap()), [&t, &u].map(String::as_str));
        assert!(out.all("association").is_empty());
        let edge = out.edge(&flow_id(line));
        assert_eq!(edge.attr("bpmnElement"), None);
        assert_eq!(
            (edge.attr("sourceElement"), edge.attr("targetElement")),
            (Some(format!("{data}_di").as_str()), Some(format!("{}_di", flow_id(flow)).as_str()))
        );
        assert_eq!(edge.attr("diacraft:name"), Some("paper"));
        assert_eq!(out.classes(), [""; 0]);
    }
}

/// With a gateway at the end of the flow, which takes no data, and with a line that has no arrowhead: an association to the flow.
#[test]
fn v10_data_on_a_flow_that_cannot_take_it_is_an_association() {
    for (master, line) in [("gateway", "data-association"), ("task", "association")] {
        let mut d = Drawing::new();
        let (t, u) = (d.drop(1, "task", "T"), d.drop(1, master, "U"));
        let data = d.drop(1, "data-object", "D");
        let flow = d.flow(1, "sequence-flow", "", [t, u]);
        let line = d.line(1, line, "", [json!({"id": data}), json!({"id": flow, "point": 0})]);
        let out = d.export();
        let direction = if master == "gateway" { "One" } else { "None" };
        assert_is(&out, line, Is::Association, ([data, flow], t), direction, master);
        assert!(out.all("ioSpecification").is_empty());
        assert_eq!(out.edge(&flow_id(line)).attr("bpmnElement"), Some(flow_id(line).as_str()));
    }
}

/// An association that ends on the line of data on a flow has no end in the file: the line stands for two elements that have ids of their own.
#[test]
fn an_association_on_the_line_of_data_on_a_flow_is_left_out() {
    let mut d = Drawing::new();
    let [t, u] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let (data, note) = (d.drop(1, "data-object", "D"), d.drop(1, "text-annotation", "Note"));
    let flow = d.flow(1, "sequence-flow", "", [t, u]);
    let line = d.line(1, "data-association", "", [json!({"id": data}), json!({"id": flow, "point": 0})]);
    d.line(1, "association", "remark", [json!({"id": note}), json!({"id": line, "point": 0})]);
    let out = d.export();
    assert!(out.all("association").is_empty());
    out.assert_noted("bpmn_write_flows_left_out", 1, &["remark"]);
}

/// An expanded sub-process takes data as a task does, and the data stands beside it.
#[test]
fn data_goes_into_an_expanded_sub_process() {
    let mut d = Drawing::new();
    let wide = d.drop_at(1, "expanded-sub-process", "X", [5.0, 5.0]);
    let task = d.drop_at(1, "task", "T", [5.0, 5.0]);
    run(&mut d.s, "container.add_member", json!({"page": 1, "ids": [task], "container": wide}));
    let data = d.drop(1, "data-object", "D");
    // A container takes a line at its connection points only.
    let flow = d.line(1, "data-association", "", [json!({"id": data}), json!({"id": wide, "point": 0})]);
    let out = d.export();
    assert_is(&out, flow, Is::In, ([data, wide], wide), "One", "into X");
    let held = out.node("X").elements().map(El::local).filter(|local| ["ioSpecification", "dataInputAssociation", "task"].contains(local));
    assert_eq!(held.collect::<Vec<_>>(), ["ioSpecification", "dataInputAssociation", "task"]);
    assert_eq!(name(out.holder(&id_of(&out, data))), "Page-1");
}

/// The file opened again has each association at the same ends, that of data on a flow too.
#[test]
fn associations_come_back_with_their_ends() {
    let mut d = Drawing::new();
    let [t, u] = ["T", "U"].map(|name| d.drop(1, "task", name));
    let (data, note) = (d.drop(1, "data-object", "D"), d.drop(1, "text-annotation", "Note"));
    let flow = d.flow(1, "sequence-flow", "go", [t, u]);
    d.line(1, "data-association", "paper", [json!({"id": data}), json!({"id": flow, "point": 0})]);
    d.flow(1, "data-association", "in", [data, t]);
    d.flow(1, "data-association", "out", [u, data]);
    d.flow(1, "association", "see", [note, u]);
    let flows = |d: &mut Drawing| -> Vec<String> {
        let graph = run(&mut d.s, "bpmn.graph", json!({"page": 1}));
        let graph = &graph;
        let all = || ["elements", "flows"].into_iter().flat_map(move |key| graph[key].as_array().unwrap());
        let named = |id: &Value| all().find(|told| told["shape"] == *id).map(|told| told["name"].clone());
        let told = |flow: &Value| json!([flow["kind"], flow["name"], named(&flow["from"]), named(&flow["to"]), flow["direction"]]);
        let mut flows: Vec<String> = graph["flows"].as_array().unwrap().iter().map(|flow| told(flow).to_string()).collect();
        flows.sort();
        flows
    };
    let before = flows(&mut d);
    assert_eq!(before.len(), 5);
    let out = d.export();
    assert_eq!(flows(&mut out.opened()), before);
}

/// The way of an association that is glued to the own point of a flow ends on the flow, half way along it.
#[test]
fn the_way_of_an_association_to_a_flow_ends_on_the_flow() {
    let mut d = Drawing::new();
    let tasks = [("T", 6.0), ("U", 1.0)].map(|(name, y)| d.drop_at(1, "task", name, [2.0, y]));
    let flow = d.flow(1, "sequence-flow", "", tasks);
    let message = d.drop_at(1, "message", "", [5.0, 3.5]);
    let association = d.line(1, "association", "", [json!({"id": message}), json!({"id": flow, "point": 0})]);
    let out = d.export();
    let way = |id: u32| -> Vec<[f64; 2]> {
        let edge = out.edge(&flow_id(id));
        edge.children_named("waypoint").map(|point| ["x", "y"].map(|axis| point.attr(axis).unwrap().parse().unwrap())).collect()
    };
    let ways = [way(flow), way(association)];
    let [[begin, end], [from, to]] =
        ways.each_ref().map(|way| <[[f64; 2]; 2]>::try_from(way.as_slice()).unwrap_or_else(|_| panic!("one leg each: {ways:?}")));
    assert!((0..2).all(|axis| (to[axis] - f64::midpoint(begin[axis], end[axis])).abs() < 0.01), "{to:?} is not half way from {begin:?} to {end:?}");
    assert!((from[1] - to[1]).abs() < 0.01 && from[0] > to[0], "one level leg from the message: {from:?} to {to:?}");
}

/// How many arcs the route of the connector `id` has: its line jumps.
fn jumps(d: &Drawing, id: u32) -> usize {
    let shape = d.doc().page(1).unwrap().shapes.walk().find(|(shape, _)| shape.id == id).unwrap().0;
    let route = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap();
    route.rows.iter().filter(|row| row.row_type.as_deref() == Some("ArcTo")).count()
}

/// A jump makes the path of a flow longer than the file has it, so that half way along it would be another place in the file that is opened. The other line hops instead.
#[test]
fn a_flow_that_an_association_ends_on_has_no_line_jump() {
    let mut d = Drawing::new();
    let mut joined = |ends: [[f64; 2]; 2]| {
        let tasks = ends.map(|at| d.drop_at(1, "task", "", at));
        d.flow(1, "sequence-flow", "", tasks)
    };
    let [flow, other] = [joined([[2.0, 5.0], [8.0, 5.0]]), joined([[4.0, 8.0], [4.0, 2.0]])];
    assert_eq!([jumps(&d, flow), jumps(&d, other)], [1, 0], "the level line hops over the upright one");
    let note = d.drop_at(1, "text-annotation", "Note", [6.5, 8.0]);
    let association = d.line(1, "association", "", [json!({"id": note}), json!({"id": flow, "point": 0})]);
    assert_eq!([jumps(&d, flow), jumps(&d, other), jumps(&d, association)], [0, 1, 0]);
    assert_eq!(Journey::of(&mut d).faults(), [""; 0]);
}
