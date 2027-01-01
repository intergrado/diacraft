//! A pool that is moved, cut and pasted or duplicated as a whole keeps its lines between the lanes: they go as far as the shapes they join. Lanes of heights that are not round in binary are
//! stacked again a hair off their places, and that is no move.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::swimlane::{ids, made, structure};
use crate::run;
use crate::support::native_common::Dir;

/// A pool of three lanes of 151, 149 and 137 pixels, with four flows between tasks and a gateway whose ends are not where a new glue would put them.
const THREE_LANES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" id="d" targetNamespace="urn:t">
<collaboration id="co"><participant id="pa" name="Shop" processRef="p"/></collaboration>
<process id="p"><laneSet id="ls"><lane id="l1" name="Sales"><flowNodeRef>a</flowNodeRef><flowNodeRef>b</flowNodeRef></lane><lane id="l2" name="Stock"><flowNodeRef>c</flowNodeRef><flowNodeRef>g</flowNodeRef></lane><lane id="l3" name="Bank"><flowNodeRef>k</flowNodeRef></lane></laneSet>
<task id="a" name="Take order"/><task id="b" name="Send bill"/><task id="c" name="Pick goods"/><task id="k" name="Book money"/><exclusiveGateway id="g" name=""/>
<sequenceFlow id="e" sourceRef="a" targetRef="c"/><sequenceFlow id="f" sourceRef="c" targetRef="g"/><sequenceFlow id="n" sourceRef="g" targetRef="k"/><sequenceFlow id="h" sourceRef="g" targetRef="b"/></process>
<bpmndi:BPMNDiagram id="dg"><bpmndi:BPMNPlane id="pl" bpmnElement="co">
<bpmndi:BPMNShape id="sp" bpmnElement="pa" isHorizontal="true"><dc:Bounds x="41" y="37" width="643" height="437"/></bpmndi:BPMNShape>
<bpmndi:BPMNShape id="s1" bpmnElement="l1" isHorizontal="true"><dc:Bounds x="71" y="37" width="613" height="151"/></bpmndi:BPMNShape>
<bpmndi:BPMNShape id="s2" bpmnElement="l2" isHorizontal="true"><dc:Bounds x="71" y="188" width="613" height="149"/></bpmndi:BPMNShape>
<bpmndi:BPMNShape id="s3" bpmnElement="l3" isHorizontal="true"><dc:Bounds x="71" y="337" width="613" height="137"/></bpmndi:BPMNShape>
<bpmndi:BPMNShape id="sk" bpmnElement="k"><dc:Bounds x="435" y="375" width="100" height="80"/></bpmndi:BPMNShape>
<bpmndi:BPMNShape id="sa" bpmnElement="a"><dc:Bounds x="120" y="75" width="100" height="80"/></bpmndi:BPMNShape>
<bpmndi:BPMNShape id="sb" bpmnElement="b"><dc:Bounds x="520" y="75" width="100" height="80"/></bpmndi:BPMNShape>
<bpmndi:BPMNShape id="sc" bpmnElement="c"><dc:Bounds x="280" y="225" width="100" height="80"/></bpmndi:BPMNShape>
<bpmndi:BPMNShape id="sg" bpmnElement="g" isMarkerVisible="true"><dc:Bounds x="460" y="240" width="50" height="50"/></bpmndi:BPMNShape>
<bpmndi:BPMNEdge id="en" bpmnElement="n"><di:waypoint x="485" y="290"/><di:waypoint x="485" y="375"/></bpmndi:BPMNEdge>
<bpmndi:BPMNEdge id="ee" bpmnElement="e"><di:waypoint x="170" y="155"/><di:waypoint x="170" y="205"/><di:waypoint x="330" y="205"/><di:waypoint x="330" y="225"/></bpmndi:BPMNEdge>
<bpmndi:BPMNEdge id="ef" bpmnElement="f"><di:waypoint x="380" y="265"/><di:waypoint x="460" y="265"/></bpmndi:BPMNEdge>
<bpmndi:BPMNEdge id="eh" bpmnElement="h"><di:waypoint x="485" y="240"/><di:waypoint x="485" y="205"/><di:waypoint x="570" y="205"/><di:waypoint x="570" y="155"/></bpmndi:BPMNEdge>
</bpmndi:BPMNPlane></bpmndi:BPMNDiagram></definitions>
"#;

/// The corners of every connector of page 1, in the order of the connectors' `ID`s.
type Lines = Vec<Vec<[f64; 2]>>;

fn opened() -> Session {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("m.bpmn", THREE_LANES.as_bytes())}));
    s
}

/// The shapes on page 1 itself, in their order: the pool is the first.
fn top_ids(s: &Session) -> Vec<u32> {
    s.document().unwrap().page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn connectors(s: &Session) -> Vec<u32> {
    let mut found: Vec<u32> = s.document().unwrap().page(1).unwrap().connects.iter().map(|c| c.from_sheet).collect();
    found.sort_unstable();
    found.dedup();
    found
}

fn lines(s: &mut Session) -> Lines {
    let of = connectors(s);
    of.iter().map(|id| serde_json::from_value(run(s, "connector.path", json!({"id": id}))["points"].clone()).unwrap()).collect()
}

fn pin(s: &mut Session, id: u32) -> [f64; 2] {
    ["PinX", "PinY"].map(|name| run(s, "sheet.cell", json!({"page": 1, "id": id, "cell": name}))["value"].as_f64().unwrap())
}

/// Where the pin of shape `id` stands on the page, in inches. (A cell reads in its own unit, and a copy's may take the unit of its page.)
fn stands_at(s: &mut Session, id: u32) -> [f64; 2] {
    let placed = run(s, "shape.placement", json!({"page": 1, "ids": [id]}));
    ["x", "y"].map(|name| placed["shapes"][0][name].as_f64().unwrap())
}

/// Every corner of `now` is its corner of `was` moved by `by`.
#[track_caller]
fn assert_carried(was: &Lines, now: &Lines, by: [f64; 2]) {
    assert_eq!(was.len(), now.len());
    let near = |p: &[f64; 2], q: &[f64; 2]| (q[0] - p[0] - by[0]).abs() < 1.0e-6 && (q[1] - p[1] - by[1]).abs() < 1.0e-6;
    for (a, b) in was.iter().zip(now) {
        assert!(a.len() == b.len() && a.iter().zip(b).all(|(p, q)| near(p, q)), "{a:?} moved by {by:?} is not {b:?}");
    }
}

#[test]
fn a_whole_pool_that_is_moved_keeps_its_lines_between_the_lanes() {
    let mut s = opened();
    let was = lines(&mut s);
    assert_eq!(was.len(), 4);
    let all = top_ids(&s);
    run(&mut s, "shape.move", json!({"ids": all, "dx": 1.0, "dy": 1.0}));
    assert_carried(&was, &lines(&mut s), [1.0, 1.0]);
}

#[test]
fn the_pool_moved_with_its_first_lane_keeps_its_lines_between_the_lanes() {
    let mut s = opened();
    let was = lines(&mut s);
    let parts = structure(&mut s);
    let named: [Json; 2] = [parts["frame"].clone(), parts["lanes"][0]["id"].clone()];
    run(&mut s, "shape.move", json!({"ids": named, "dx": 1.0, "dy": 1.0}));
    assert_carried(&was, &lines(&mut s), [1.0, 1.0]);
}

#[test]
fn a_whole_pool_that_is_cut_and_pasted_keeps_its_lines_between_the_lanes() {
    let mut s = opened();
    let was = lines(&mut s);
    let all = top_ids(&s);
    let at = stands_at(&mut s, all[0]);
    run(&mut s, "edit.cut", json!({"ids": all}));
    run(&mut s, "edit.paste", json!({}));
    let first = top_ids(&s)[0];
    let now = stands_at(&mut s, first);
    assert_carried(&was, &lines(&mut s), [now[0] - at[0], now[1] - at[1]]);
}

#[test]
fn a_whole_pool_that_is_duplicated_keeps_its_lines_between_the_lanes() {
    let mut s = opened();
    let was = lines(&mut s);
    let all = top_ids(&s);
    let at = stands_at(&mut s, all[0]);
    run(&mut s, "shape.duplicate", json!({"ids": all}));
    run(&mut s, "shape.delete", json!({"ids": all}));
    let first = top_ids(&s)[0];
    let now = stands_at(&mut s, first);
    assert_carried(&was, &lines(&mut s), [now[0] - at[0], now[1] - at[1]]);
}

#[test]
fn a_line_whose_end_moved_by_a_thousandth_of_an_inch_follows_it() {
    let mut s = opened();
    let was = lines(&mut s);
    let first = connectors(&s)[0];
    let page = s.document().unwrap().page(1).unwrap();
    let end = page.connects.iter().find(|c| c.from_sheet == first && c.from_cell.as_deref() == Some("EndX")).unwrap().to_sheet;
    // Up, along the line: to the side of it the task's points do not count, and the line stays straight under the point of the gateway.
    run(&mut s, "shape.move", json!({"ids": [end], "dx": 0.0, "dy": 0.001}));
    let now = lines(&mut s);
    let gone = |p: &[f64; 2], q: &[f64; 2]| (p[0] - q[0]).abs().max((p[1] - q[1]).abs()) > 9.0e-4;
    assert!(was[0].len() != now[0].len() || was[0].iter().zip(&now[0]).any(|(p, q)| gone(p, q)), "{:?} did not follow: {:?}", was[0], now[0]);
}

#[test]
fn a_lane_a_hair_off_its_place_is_not_put_back_by_a_move() {
    let (mut s, r) = made("horizontal");
    let lane = ids(&r["lanes"])[1];
    let at = pin(&mut s, lane);
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": lane, "cell": "PinY", "force": true, "formula": format!("{:.9} in", at[1] + 5.0e-9)}));
    let was = pin(&mut s, lane);
    let all = top_ids(&s);
    run(&mut s, "shape.move", json!({"ids": all, "dx": 1.0, "dy": 1.0}));
    let now = pin(&mut s, lane);
    assert!((now[1] - was[1] - 1.0).abs() < 1.0e-10, "the lane was written again: {} to {}", was[1], now[1]);
}
