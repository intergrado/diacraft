//! The page of Create from Selection that keeps its swimlanes: the flowchart that the steps stand in is copied with all its lanes and phases and nothing else, and each step goes into the copies of
//! the lane and the phase that held it.

use diacraft_doc::{CellAddr, Shape};

use super::move_files::reopened;
use super::move_out::{at, boxed, move_out, on_page, pin, there};
use super::stand_in::join;
use super::*;
use crate::draw::container::lanes::swimlane_cells::{master, model, of_master, opened, shape_at, tied};

/// The words for shapes whose lanes could not be copied.
const WITHOUT: &str = "without their swimlanes, which DiaCraft cannot copy.";

/// The two ways the lanes of a flowchart lie, as `swimlane.create` names them: one under the next, and side by side.
const LYING: &str = "horizontal";
const STANDING: &str = "vertical";

/// The drawing of the vectors: a flowchart with the phases "Ask" and "Do", 3 and 4 in wide, and the steps A, B and C joined in a row, A and B in its first lane and phase, C in the second ones.
struct Chart {
    s: Session,
    frame: u32,
    lanes: Vec<u32>,
    phases: Vec<u32>,
    steps: [u32; 3],
    flows: [u32; 2],
}

/// A session with one page, 8.5 by 11 in.
fn letter() -> Session {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11}));
    s
}

/// The flowchart, its lanes lying as `orientation` says with these titles and thicknesses, and the upper left corner of its frame's box at `corner`.
fn chart(orientation: &str, lanes: &[(&str, f64)], corner: (f64, f64)) -> Chart {
    let mut s = letter();
    let (titles, thick): (Vec<&str>, Vec<f64>) = lanes.iter().copied().unzip();
    let params = json!({"x": 1, "y": 8, "length": 7.5, "orientation": orientation, "labels": titles, "thicknesses": thick, "phases": 2});
    let made = run(&mut s, "swimlane.create", params);
    let list = |key: &str| -> Vec<u32> { made[key].as_array().unwrap().iter().map(number).collect() };
    let (frame, lanes, phases) = (number(&made["frame"]), list("lanes"), list("phases"));
    for (phase, title, width) in [(phases[0], "Ask", 3), (phases[1], "Do", 4)] {
        run(&mut s, "shape.set_text", json!({"id": phase, "text": title}));
        run(&mut s, "swimlane.resize", json!({"id": phase, "size": width}));
    }
    let [left, _, _, top] = boxed(&s, 1, frame);
    run(&mut s, "shape.move", json!({"ids": [frame], "dx": corner.0 - left, "dy": corner.1 - top}));
    let steps = [("A", 0, 0, 0.75), ("B", 0, 0, 2.25), ("C", 1, 1, 2.0)].map(|(letter, lane, phase, along)| {
        let (lane, phase) = (boxed(&s, 1, lanes[lane]), boxed(&s, 1, phases[phase]));
        let middle = |of: [f64; 4]| (of[0].midpoint(of[2]), of[1].midpoint(of[3]));
        let (x, y) = if orientation == LYING { (phase[0] + along, middle(lane).1) } else { (middle(lane).0, phase[3] - along) };
        let id = drop_shape(&mut s, "process", x, y);
        run(&mut s, "shape.set_text", json!({"id": id, "text": letter}));
        id
    });
    let flows = [(0, 1), (1, 2)].map(|(from, to)| join(&mut s, steps[from], steps[to]));
    Chart { s, frame, lanes, phases, steps, flows }
}

/// The flowchart of V15 with its frame 1 in from the left and 2 in from the top edge of the page.
fn sales_and_stock(orientation: &str) -> Chart {
    chart(orientation, &[("Sales", 2.0), ("Stock", 1.5)], (1.0, 9.0))
}

/// The shapes a container holds.
fn members(s: &mut Session, page: u32, id: u32) -> Vec<u32> {
    let said = run(s, "container.info", json!({"page": page, "ids": [id]}));
    said["containers"][0]["members"].as_array().unwrap().iter().map(number).collect()
}

/// The structures of a page as `swimlane.info` tells them.
fn structures(s: &mut Session, page: u32) -> Vec<Json> {
    run(s, "swimlane.info", json!({"page": page}))["structures"].as_array().unwrap().clone()
}

/// The `ID`s of the lanes or the phases (`list`) of a structure.
fn parts_of(structure: &Json, list: &str) -> Vec<u32> {
    structure[list].as_array().unwrap().iter().map(|part| number(&part["id"])).collect()
}

/// `value` with every number in it as a text of six decimals: two sizes that differ by less are one.
fn rounded(value: &Json) -> Json {
    match value {
        Json::Number(n) => json!(format!("{:.6}", n.as_f64().unwrap())),
        Json::Array(items) => items.iter().map(rounded).collect(),
        Json::Object(map) => map.iter().map(|(key, item)| (key.clone(), rounded(item))).collect(),
        other => other.clone(),
    }
}

/// What `swimlane.info` tells of the structures of a page that is not an `ID` or a place: the titles, sizes, sides, direction, margin and style.
fn told(s: &mut Session, page: u32) -> Vec<Json> {
    let mut found = structures(s, page);
    for structure in &mut found {
        let map = structure.as_object_mut().unwrap();
        for key in ["frame", "lane_list", "phase_list", "rect"] {
            map.remove(key);
        }
        for list in ["lanes", "phases"] {
            for part in map[list].as_array_mut().unwrap() {
                let part = part.as_object_mut().unwrap();
                part.remove("id");
                part.remove("rect");
            }
        }
    }
    found.iter().map(rounded).collect()
}

/// The shapes `ids` of the first page without what ties them to others.
fn untied(s: &Session, ids: &[u32]) -> Vec<Shape> {
    let page = doc(s).page(1).unwrap();
    let bare = |id: &u32| {
        let mut shape = (**page.shapes.iter().find(|shape| shape.id == *id).unwrap()).clone();
        std::sync::Arc::make_mut(&mut shape.sheet).remove_cell(&CellAddr::direct("Relationships"));
        shape
    };
    ids.iter().map(bare).collect()
}

/// Every shape of the flowchart itself on the first page.
fn own_shapes(c: &mut Chart) -> Vec<u32> {
    let structure = structures(&mut c.s, 1)[0].clone();
    let lists = [c.frame, number(&structure["lane_list"]), number(&structure["phase_list"])];
    lists.into_iter().chain(c.lanes.iter().copied()).chain(c.phases.iter().copied()).collect()
}

#[test]
fn spp_v15_the_page_has_the_same_flowchart_in_its_corner_and_each_step_in_its_own_lane() {
    for (orientation, right_to_left) in [(LYING, false), (STANDING, false), (LYING, true)] {
        let mut c = sales_and_stock(orientation);
        if right_to_left {
            run(&mut c.s, "swimlane.direction", json!({"direction": "right_to_left"}));
        }
        let [a, b, step] = c.steps;
        let own = own_shapes(&mut c);
        let (before, tells, bare, held) = (steps(&c.s), told(&mut c.s, 1), untied(&c.s, &own), snapshot(&c.s).document);
        let old = [b, step].map(|id| pin(&c.s, 1, id));
        let got = move_out(&mut c.s, &[b, step]);
        let (id, target) = (number(&got["id"]), number(&got["target"]));
        assert_eq!(tells.len(), 1);
        assert_eq!((tells[0]["phases"][0]["width"].clone(), tells[0]["phases"][1]["width"].clone()), (json!("3.000000"), json!("4.000000")));
        assert_eq!(told(&mut c.s, target), tells, "{orientation}: the same titles, sizes, direction and phases");
        let made = structures(&mut c.s, target)[0].clone();
        assert_eq!((got["lanes"].clone(), got["notes"].clone()), (json!([made["frame"]]), json!([])), "{got}");
        let corner = boxed(&c.s, target, number(&made["frame"]));
        at((corner[0], corner[3]), (0.25, 10.75), "the frame's box, its line not counted");
        // The steps keep their place in the flowchart, and each is in its own lane.
        let new = [b, step].map(|from| there(&got, "moved", from));
        for ((new, was), what) in new.into_iter().zip(old).zip(["B", "C"]) {
            at(pin(&c.s, target, new), (was.0 - 0.75, was.1 + 1.75), &format!("{orientation}: {what}"));
        }
        let lanes = parts_of(&made, "lanes");
        assert_eq!([members(&mut c.s, target, lanes[0]), members(&mut c.s, target, lanes[1])], [vec![new[0]], vec![new[1]]], "{orientation}");
        // The flowchart's own seven shapes behind the steps and the connector between them, and nothing else.
        let line = there(&got, "moved", c.flows[1]);
        let all = on_page(&c.s, target);
        assert_eq!((all.len(), &all[7..]), (own.len() + 3, &[new[0], new[1], line][..]), "{orientation}: {all:?}");
        // The overview: the flowchart as it was, with A, the shape left and the connector between them in the first lane.
        assert_eq!(told(&mut c.s, 1), tells);
        assert_eq!(untied(&c.s, &own), bare, "{orientation}: every cell of the flowchart on the overview but its ties");
        assert_eq!([members(&mut c.s, 1, c.lanes[0]), members(&mut c.s, 1, c.lanes[1])], [vec![a, c.flows[0], id], vec![]], "{orientation}");
        at(pin(&c.s, 1, id), old[0], "the shape left, at B's old place");
        assert_eq!((steps(&c.s), next_undo(&c.s)), (before + 1, Some("Move to Sub-Process")));
        check_session(&c.s).unwrap();
        run(&mut c.s, "edit.undo", json!({}));
        assert_eq!(snapshot(&c.s).document, held, "{orientation}: one Undo gives all of it back");
    }
}

#[test]
fn spp_v15_a_flowchart_in_the_corner_is_copied_to_the_same_place() {
    for orientation in [LYING, STANDING] {
        let mut c = chart(orientation, &[("Sales", 2.0), ("Stock", 1.5)], (0.25, 10.75));
        let [_, b, step] = c.steps;
        let old = [b, step].map(|id| pin(&c.s, 1, id));
        let got = move_out(&mut c.s, &[b, step]);
        for (from, was) in [b, step].into_iter().zip(old) {
            at(pin(&c.s, number(&got["target"]), there(&got, "moved", from)), was, orientation);
        }
    }
}

#[test]
fn spp_v16_a_lane_and_a_phase_that_hold_nothing_come_too() {
    for orientation in [LYING, STANDING] {
        let mut c = chart(orientation, &[("Sales", 2.0), ("Stock", 1.5), ("Office", 1.0)], (1.0, 9.0));
        let [a, b, step] = c.steps;
        let place = pin(&c.s, 1, b);
        let got = move_out(&mut c.s, &[a, b]);
        let (id, target) = (number(&got["id"]), number(&got["target"]));
        let made = structures(&mut c.s, target)[0].clone();
        let titles =
            |list: &str| -> Vec<String> { made[list].as_array().unwrap().iter().map(|part| part["text"].as_str().unwrap().to_owned()).collect() };
        assert_eq!(
            (titles("lanes"), titles("phases")),
            (["Sales", "Stock", "Office"].map(str::to_owned).to_vec(), vec!["Ask".to_owned(), "Do".to_owned()])
        );
        let held: Vec<Vec<u32>> = parts_of(&made, "lanes").into_iter().map(|lane| members(&mut c.s, target, lane)).collect();
        let first = [a, b, c.flows[0]].map(|from| there(&got, "moved", from));
        assert_eq!(held, [first.to_vec(), vec![], vec![]], "{orientation}: the two steps and the connector between them");
        at(pin(&c.s, 1, id), place, "the only flow that crosses goes out from B");
        assert_eq!([members(&mut c.s, 1, c.lanes[0]), members(&mut c.s, 1, c.lanes[1])], [vec![id], vec![step]]);
        check_session(&c.s).unwrap();
    }
}

/// On an A4 page the frame stands 10 mm from the left and the top edge, as it was read in the reference.
#[test]
fn spp_r30_on_a_metric_page_the_frame_stands_ten_millimetres_from_the_edges() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "metric"}));
    // The frame passes the right edge, and the page is not to grow for it.
    run(&mut s, "page.auto_size", json!({"on": false}));
    let mm = |n: f64| n / 25.4;
    run(&mut s, "page.size", json!({"width": mm(297.0), "height": mm(210.0)}));
    let params = json!({"x": mm(61.5), "y": mm(135.0), "length": mm(277.0), "thickness": mm(30.0), "lanes": 2, "phases": 1});
    let made = run(&mut s, "swimlane.create", params);
    let old = boxed(&s, 1, number(&made["frame"]));
    at((old[0], old[3]), (mm(61.5), mm(150.0)), "the frame on the overview, with its title of 10 mm and its band of 5");
    let [one, two] = [172.5, 242.5].map(|x| drop_shape(&mut s, "process", mm(x), mm(120.0)));
    join(&mut s, one, two);
    let got = move_out(&mut s, &[one, two]);
    let target = number(&got["target"]);
    let frame = boxed(&s, target, number(&got["lanes"][0]));
    at((frame[0], frame[3]), (mm(10.0), mm(200.0)), "the frame");
    at((frame[2] - frame[0], frame[3] - frame[1]), (mm(277.0), mm(75.0)), "its size");
    at(pin(&s, target, there(&got, "moved", one)), (mm(121.0), mm(170.0)), "the first step");
    at(pin(&s, target, there(&got, "moved", two)), (mm(191.0), mm(170.0)), "the second step");
}

/// At 1 in to 10 in the gap is a quarter of an inch of paper, 2.5 in of the drawing, and the steps keep their place in the frame.
#[test]
fn spp_r30_on_a_scaled_page_the_gap_of_the_frame_is_a_length_on_paper() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 11, "height": 8.5}));
    run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 10, "drawing_unit": "in"}));
    let made = run(&mut s, "swimlane.create", json!({"x": 2, "y": 6, "length": 7, "thickness": 1.5, "lanes": 2}));
    let [left, bottom, _, top] = boxed(&s, 1, number(&made["lanes"][0]));
    let [one, two] = [20.0, 40.0].map(|along| {
        let id = drop_shape(&mut s, "process", (left + along) / 10.0, bottom.midpoint(top) / 10.0);
        at(pin(&s, 1, id), (left + along, bottom.midpoint(top)), "the step on the overview");
        id
    });
    let (old, places) = (boxed(&s, 1, number(&made["frame"])), [one, two].map(|id| pin(&s, 1, id)));
    let got = move_out(&mut s, &[one, two]);
    let target = number(&got["target"]);
    let frame = boxed(&s, target, number(&got["lanes"][0]));
    at((frame[0], frame[3]), (2.5, 82.5), "the frame");
    for (from, was) in [one, two].into_iter().zip(places) {
        let now = pin(&s, target, there(&got, "moved", from));
        at((now.0 - frame[0], now.1 - frame[3]), (was.0 - old[0], was.1 - old[3]), "a step in the frame");
    }
    check_session(&s).unwrap();
}

/// A flowchart of one lane, 2 in long, with its first lane's corner at (`x`, `y`) and a step in it. → its frame and the step.
fn small(s: &mut Session, x: f64, y: f64) -> (u32, u32) {
    let made = run(s, "swimlane.create", json!({"x": x, "y": y, "length": 2, "thickness": 1, "lanes": 1}));
    let [left, bottom, right, top] = boxed(s, 1, number(&made["lanes"][0]));
    (number(&made["frame"]), drop_shape(s, "process", left.midpoint(right) + 0.25, bottom.midpoint(top)))
}

#[test]
fn spp_r30_two_flowcharts_keep_their_distance_and_the_box_round_both_is_in_the_corner() {
    let mut s = letter();
    let mut charts = [small(&mut s, 1.0, 4.0), small(&mut s, 5.0, 8.0)];
    let drawn = on_page(&s, 1);
    charts.sort_by_key(|(frame, _)| drawn.iter().position(|id| id == frame));
    let old = charts.map(|(frame, _)| boxed(&s, 1, frame));
    // Named the other way round: the copies are in the order of the drawing.
    let got = move_out(&mut s, &[charts[1].1, charts[0].1]);
    let target = number(&got["target"]);
    let made: Vec<u32> = got["lanes"].as_array().unwrap().iter().map(number).collect();
    assert_eq!(made.len(), 2, "{got}");
    let now = [made[0], made[1]].map(|id| boxed(&s, target, id));
    let corner = (now[0][0].min(now[1][0]), now[0][3].max(now[1][3]));
    at(corner, (0.25, 10.75), "the box round both frames");
    let between = |of: [[f64; 4]; 2]| (of[1][0] - of[0][0], of[1][3] - of[0][3]);
    at(between(now), between(old), "their distance");
    let held: Vec<Vec<u32>> = structures(&mut s, target).iter().map(|st| members(&mut s, target, parts_of(st, "lanes")[0])).collect();
    assert_eq!(held, charts.map(|(_, step)| vec![there(&got, "moved", step)]), "{got}");
    check_session(&s).unwrap();
}

#[test]
fn spp_r35_only_the_flowchart_of_a_step_that_moves_is_copied() {
    let mut s = letter();
    let (_, step) = small(&mut s, 1.0, 4.0);
    small(&mut s, 5.0, 8.0);
    // A shape in no lane goes by the shift of the frame and is in none there.
    let free = drop_shape(&mut s, "process", 6.0, 2.0);
    let old = [step, free].map(|id| pin(&s, 1, id));
    let got = move_out(&mut s, &[step, free]);
    let target = number(&got["target"]);
    let found = structures(&mut s, target);
    assert_eq!((found.len(), got["lanes"].as_array().unwrap().len(), got["notes"].clone()), (1, 1, json!([])), "{got}");
    let [new_step, new_free] = [step, free].map(|from| there(&got, "moved", from));
    assert_eq!(members(&mut s, target, parts_of(&found[0], "lanes")[0]), [new_step]);
    let now = [new_step, new_free].map(|id| pin(&s, target, id));
    at((now[1].0 - now[0].0, now[1].1 - now[0].1), (old[1].0 - old[0].0, old[1].1 - old[0].1), "the shape in no lane, from the step");
}

#[test]
fn spp_r55_sixteen_flowcharts_are_copied_and_one_more_refuses() {
    let mut s = letter();
    let steps: Vec<u32> = (0..17)
        .map(|n| {
            let (column, row) = (f64::from(n % 3), f64::from(n / 3));
            small(&mut s, 0.25 + 2.75 * column, 10.0 - 1.75 * row).1
        })
        .collect();
    let words = refused(&mut s, "process.move_to_subprocess", json!({"page": 1, "ids": steps}));
    assert!(words.contains("more than 16 cross-functional flowcharts"), "{words}");
    assert_eq!(pages(&s), ["Page-1"]);
    let got = move_out(&mut s, &steps[..16]);
    assert_eq!(got["lanes"].as_array().unwrap().len(), 16, "{got}");
    assert_eq!(structures(&mut s, number(&got["target"])).len(), 16);
    check_session(&s).unwrap();
}

#[test]
fn spp_r35_nothing_that_stands_in_the_lanes_or_is_tied_to_them_is_copied() {
    let mut c = sales_and_stock(LYING);
    let [_, b, step] = c.steps;
    let sales = c.lanes[0];
    run(&mut c.s, "comment.add", json!({"id": sales, "text": "Who?"}));
    let callout = number(&run(&mut c.s, "callout.insert", json!({"ids": [sales]}))["id"]);
    let got = move_out(&mut c.s, &[b, step]);
    let target = number(&got["target"]);
    assert_eq!(on_page(&c.s, target).len(), 7 + 3, "the flowchart, the two steps and their connector: {got}");
    let comments = run(&mut c.s, "comment.list", json!({}))["comments"].clone();
    assert_eq!((comments.as_array().unwrap().len(), comments[0]["page"].clone(), comments[0]["shape"].clone()), (1, json!(1), json!(sales)));
    assert_eq!(run(&mut c.s, "callout.list", json!({"page": 1, "id": callout}))["target"], json!(sales), "the callout stays with its lane");
    let lane = parts_of(&structures(&mut c.s, target)[0], "lanes")[0];
    let copy = doc(&c.s).page(target).unwrap().shapes.iter().find(|shape| shape.id == lane).unwrap().clone();
    let ties = copy.sheet.cell("Relationships").and_then(|cell| cell.formula.text()).unwrap().to_owned();
    assert!(!ties.contains("DEPENDSON(3") && !ties.contains("REF()"), "the copy names no callout and no shape that stayed: {ties}");
}

#[test]
fn spp_r35_a_container_in_a_lane_keeps_what_it_holds_and_stands_in_the_copy_of_the_lane() {
    let mut c = sales_and_stock(LYING);
    let [_, b, step] = c.steps;
    let k = number(&run(&mut c.s, "container.add", json!({"ids": [b]}))["id"]);
    assert!(members(&mut c.s, 1, c.lanes[0]).contains(&k), "the container is in the lane");
    let got = move_out(&mut c.s, &[k, step]);
    let target = number(&got["target"]);
    let lanes = parts_of(&structures(&mut c.s, target)[0], "lanes");
    let [new_k, new_b, new_step] = [k, b, step].map(|from| there(&got, "moved", from));
    assert_eq!(members(&mut c.s, target, new_k), [new_b], "{got}");
    assert_eq!([members(&mut c.s, target, lanes[0]), members(&mut c.s, target, lanes[1])], [vec![new_k], vec![new_step]]);
    check_session(&c.s).unwrap();
    // The step alone: its container stays, and the step is in the lane the container is in.
    run(&mut c.s, "edit.undo", json!({}));
    let got = move_out(&mut c.s, &[b, step]);
    let target = number(&got["target"]);
    let lanes = parts_of(&structures(&mut c.s, target)[0], "lanes");
    assert_eq!(members(&mut c.s, target, lanes[0]), [there(&got, "moved", b)], "{got}");
    assert_eq!(members(&mut c.s, 1, k), [number(&got["id"])], "the shape left is in the container");
    check_session(&c.s).unwrap();
}

/// A flowchart as another program writes one, `named` as its masters name the lists: frame 1 round the list of lanes 2 and the list of phases 3; lanes 4 and 5; phases 7 and 8, their line at
/// x = 4; the steps 9 and 10 in the first lane, one in each phase, each tied to its lane and to its phase; and the shape 11 beside the flowchart.
fn of_another_program(named: bool) -> diacraft_doc::Document {
    let name = |n: &'static str| named.then_some(n);
    let masters = vec![
        master(1, name("CFF Container"), "Container"),
        master(2, name("Swimlane List"), "List"),
        master(3, name("Phase List"), "List"),
        master(4, name("Swimlane"), "Container"),
        master(5, name("Separator"), "Container"),
    ];
    model(
        vec![
            tied(of_master(shape_at(1, (1.5, 3.0, 8.0, 7.0)), 1), &[(1, &[2, 3])]),
            tied(of_master(shape_at(3, (2.5, 3.0, 8.0, 6.5)), 3), &[(4, &[1]), (2, &[7, 8])]),
            tied(of_master(shape_at(7, (2.5, 3.0, 5.0, 6.5)), 5), &[(5, &[3]), (1, &[9])]),
            tied(of_master(shape_at(8, (5.0, 3.0, 8.0, 6.5)), 5), &[(5, &[3]), (1, &[10])]),
            tied(of_master(shape_at(2, (2.0, 3.0, 8.0, 6.0)), 2), &[(4, &[1]), (2, &[4, 5])]),
            tied(of_master(shape_at(4, (2.0, 4.5, 8.0, 6.0)), 4), &[(5, &[2]), (1, &[9, 10])]),
            tied(of_master(shape_at(5, (2.0, 3.0, 8.0, 4.5)), 4), &[(5, &[2])]),
            tied(shape_at(9, (3.0, 5.0, 4.0, 5.5)), &[(4, &[4, 7])]),
            tied(shape_at(10, (6.0, 5.0, 7.0, 5.5)), &[(4, &[4, 8])]),
            shape_at(11, (0.25, 5.0, 1.0, 5.5)),
        ],
        masters,
    )
}

#[test]
fn spp_r35_a_flowchart_of_another_program_is_copied_and_its_steps_are_in_their_phases_too() {
    let (mut s, _dir, _path) = opened(&of_another_program(true));
    join(&mut s, 11, 9);
    let tells = told(&mut s, 1);
    let old = pin(&s, 1, 10);
    let got = move_out(&mut s, &[9, 10]);
    let (id, target) = (number(&got["id"]), number(&got["target"]));
    assert_eq!((got["lanes"].as_array().unwrap().len(), got["notes"].clone()), (1, json!([])), "{got}");
    assert_eq!((told(&mut s, target), told(&mut s, 1)), (tells.clone(), tells));
    let made = structures(&mut s, target)[0].clone();
    let (lanes, phases) = (parts_of(&made, "lanes"), parts_of(&made, "phases"));
    let [one, two] = [9, 10].map(|from| there(&got, "moved", from));
    let held = |s: &mut Session, page: u32, ids: &[u32]| -> Vec<Vec<u32>> { ids.iter().map(|id| members(s, page, *id)).collect() };
    assert_eq!(held(&mut s, target, &lanes), [vec![one, two], vec![]]);
    assert_eq!(held(&mut s, target, &phases), [vec![one], vec![two]]);
    // The frame's corner, 8.5 in high the page, takes the steps along.
    let corner = boxed(&s, target, number(&made["frame"]));
    at((corner[0], corner[3]), (0.25, 8.25), "the frame");
    at(pin(&s, target, two), (old.0 - 1.25, old.1 + 1.25), "the second step");
    // The shape left takes the place of the first step, in its lane and in its phase.
    assert_eq!(held(&mut s, 1, &[4, 5, 7, 8]), [vec![id], vec![], vec![id], vec![]], "{got}");
    // No row of DiaCraft's is written into the copies.
    for part in lanes.iter().chain(&phases).chain([&number(&made["frame"]), &number(&made["lane_list"])]) {
        let shape = doc(&s).page(target).unwrap().shapes.iter().find(|shape| shape.id == *part).unwrap().clone();
        assert!(!format!("{:?}", shape.sheet).contains("DiaCraft"), "shape {part}");
    }
    check_session(&s).unwrap();
}

#[test]
fn spp_r35_steps_of_a_flowchart_whose_parts_are_not_known_move_without_lanes_and_one_note_says_so() {
    let (mut s, _dir, _path) = opened(&of_another_program(false));
    assert!(structures(&mut s, 1).is_empty(), "no name tells the two lists apart");
    let got = move_out(&mut s, &[9, 10]);
    let target = number(&got["target"]);
    let words = format!("2 shapes moved to page \"{}\" {WITHOUT}", got["name"].as_str().unwrap());
    assert_eq!((got["lanes"].clone(), got["notes"].clone()), (json!([]), json!([words])), "{got}");
    assert_eq!(on_page(&s, target), [9, 10].map(|from| there(&got, "moved", from)));
    check_session(&s).unwrap();
}

#[test]
fn spp_v15_the_flowchart_is_the_same_after_a_save_and_an_open() {
    let mut c = sales_and_stock(LYING);
    let [_, b, step] = c.steps;
    let got = move_out(&mut c.s, &[b, step]);
    let target = number(&got["target"]);
    let tells = told(&mut c.s, target);
    let places = [b, step].map(|from| pin(&c.s, target, there(&got, "moved", from)));
    reopened(&mut c.s, |again, name, [first, second]| {
        assert_eq!((told(again, first), told(again, second)), (tells.clone(), tells.clone()), "{name}");
        let lanes = parts_of(&structures(again, second)[0], "lanes");
        for (lane, letter, place) in [(lanes[0], "B", places[0]), (lanes[1], "C", places[1])] {
            let held = members(again, second, lane);
            assert_eq!(held.iter().map(|id| text(again, second, *id)).collect::<Vec<_>>(), [letter], "{name}");
            at(pin(again, second, held[0]), place, name);
        }
    });
}
