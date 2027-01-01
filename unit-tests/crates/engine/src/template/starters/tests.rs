//! What the tables of the finished BPMN processes keep, read from the tables alone: the room between everything on both papers, and the rules of the notation.

mod fits;
mod rooms;

use std::collections::HashSet;

use super::*;
use rooms::{ROOMS, Rooms};

/// A line of a name or of a flow's text: 8 pt letters on 9 pt lines.
const LINE: f64 = 9.0 / 72.0;

/// How far below its shape a name starts.
const BELOW: f64 = 0.08;

/// Two things meet when they are not this far apart.
const APART: f64 = 1.0e-6;

/// The strips of the names of a pool and of its lanes, half an inch each, take this much of a pool's left side.
const STRIPS: f64 = 1.0;

/// A process laid out on a page from its tables.
struct Laid {
    /// The whole of each pool, from the top.
    pools: Vec<Area>,
    /// Where the elements of a lane stand, right of the strips, with the place of its pool.
    lanes: Vec<(usize, Area)>,
    shapes: Vec<Area>,
    /// The place in `lanes` of each element's.
    lane_of: Vec<usize>,
    names: Vec<Option<Area>>,
    /// The corners of each flow.
    paths: Vec<Vec<Place>>,
    texts: Vec<Option<Area>>,
    sheet: Area,
    faults: Vec<String>,
}

/// Left, bottom, right and top, in inches on the page.
type Area = [f64; 4];

type Place = (f64, f64);

impl Laid {
    fn new(starter: &Starter, rooms: &Rooms, units: Units) -> Laid {
        let (dx, dy) = bpmn_shift(units);
        let (mut pools, mut lanes) = (Vec::new(), Vec::new());
        for (n, pool) in starter.pools.iter().enumerate() {
            let height: f64 = pool.lanes.iter().map(|(_, thickness)| thickness).sum();
            let (left, right, mut top) = (0.3 + dx, 10.7 + dx, pool.bottom + height + dy);
            pools.push([left, pool.bottom + dy, right, top]);
            for (_, thickness) in pool.lanes {
                lanes.push((n, [left + STRIPS, top - thickness, right, top]));
                top -= thickness;
            }
        }
        let shapes: Vec<Area> = starter
            .elements
            .iter()
            .map(|e| {
                let ((x, y), (w, h)) = ((e.at.0 + dx, e.at.1 + dy), size_of(e));
                [x - w / 2.0, y - h / 2.0, x + w / 2.0, y + h / 2.0]
            })
            .collect();
        let lane_of = shapes.iter().map(|s| lanes.iter().position(|(_, lane)| inside(middle(s), lane)).expect("an element is in a lane")).collect();
        let names = shapes
            .iter()
            .zip(rooms.names)
            .map(|(s, (width, lines))| {
                let (x, top) = (f64::midpoint(s[0], s[2]), s[1] - BELOW);
                (*lines > 0.0).then_some([x - width / 2.0, top - lines * LINE, x + width / 2.0, top])
            })
            .collect();
        let end = |end: End| match end {
            End::Element(number, point) => on(&shapes[number - 1], point_of(starter.elements[number - 1].master, point)),
            End::Pool(n, point) => on(&pools[n], (f64::from(point + 1) / 16.0, 0.0)),
        };
        let paths: Vec<Vec<Place>> =
            starter.flows.iter().map(|flow| path(end(flow.from), end(flow.to), leaves_upright(starter, flow.from))).collect();
        let texts = paths
            .iter()
            .zip(rooms.texts)
            .map(|(path, width)| {
                let (x, y) = halfway(path);
                (*width > 0.0).then_some([x - width / 2.0, y - LINE / 2.0, x + width / 2.0, y + LINE / 2.0])
            })
            .collect();
        let (width, height, margin) = if units == Units::Us { (11.0, 8.5, 0.25) } else { (297.0 / 25.4, 210.0 / 25.4, 10.0 / 25.4) };
        let sheet = [margin, margin, width - margin, height - margin];
        Laid { pools, lanes, shapes, lane_of, names, paths, texts, sheet, faults: Vec::new() }
    }

    fn hold(&mut self, kept: bool, fault: impl FnOnce() -> String) {
        if !kept {
            self.faults.push(fault());
        }
    }

    /// Every distance. → what does not keep it.
    fn walk(mut self, starter: &Starter) -> Vec<String> {
        self.walk_shapes_and_names(starter);
        for n in 0..starter.flows.len() {
            self.walk_flow(starter, n);
            self.walk_text(n);
        }
        for n in 0..self.pools.len() {
            let room = room_in(&self.pools[n], &self.sheet);
            self.hold(room >= 0.0, || format!("pool {n} is past the print margins"));
        }
        self.faults
    }

    fn walk_shapes_and_names(&mut self, starter: &Starter) {
        for n in 0..self.shapes.len() {
            let (shape, lane) = (self.shapes[n], self.lanes[self.lane_of[n]].1);
            self.hold(room_in(&shape, &lane) >= 0.08 - APART, || format!("element {} is too near its lane's edge", n + 1));
            // The timer stands on the edge of the task before it.
            let task = is_boundary(&starter.elements[n]).then(|| n.wrapping_sub(1));
            for m in (0..n).filter(|m| Some(*m) != task) {
                self.hold(gap(&shape, &self.shapes[m]) >= 0.19 - APART, || format!("elements {} and {} are too near", m + 1, n + 1));
            }
            let Some(name) = self.names[n] else { continue };
            self.hold(room_in(&name, &lane) >= 0.04 - APART, || format!("the name of element {} is too near its lane's edge", n + 1));
            for m in 0..self.shapes.len() {
                self.hold(gap(&name, &self.shapes[m]) >= 0.03 - APART, || format!("the name of element {} is too near element {}", n + 1, m + 1));
            }
            for m in 0..n {
                let clear = self.names[m].is_none_or(|other| gap(&name, &other) >= 0.03 - APART);
                self.hold(clear, || format!("the names of elements {} and {} are too near", m + 1, n + 1));
            }
        }
    }

    fn walk_flow(&mut self, starter: &Starter, n: usize) {
        let (flow, path) = (starter.flows[n], self.paths[n].clone());
        let is_end = |element: usize| [flow.from, flow.to].iter().any(|end| matches!(end, End::Element(number, _) if *number == element + 1));
        for leg in path.windows(2) {
            let line = area_of(leg[0], leg[1]);
            self.hold((line[2] - line[0]).max(line[3] - line[1]) >= 0.2 - APART, || format!("a leg of flow {} is too short", n + 1));
            let backward = flow.master == "bpmn.sequence-flow" && leg[1].0 < leg[0].0 - APART;
            self.hold(!backward, || format!("flow {} runs to the left", n + 1));
            for m in (0..self.shapes.len()).filter(|m| !is_end(*m)) {
                self.hold(gap(&line, &self.shapes[m]) > APART, || format!("flow {} meets element {}", n + 1, m + 1));
            }
            for m in 0..self.names.len() {
                let clear = self.names[m].is_none_or(|name| gap(&line, &name) > APART);
                self.hold(clear, || format!("flow {} meets the name of element {}", n + 1, m + 1));
            }
            for m in 0..self.pools.len() {
                let [left, bottom, _, top] = self.pools[m];
                self.hold(gap(&line, &[left, bottom, left + STRIPS, top]) > APART, || format!("flow {} meets a strip of pool {m}", n + 1));
            }
            for m in 0..n {
                let clear = self.paths[m].windows(2).all(|other| gap(&line, &area_of(other[0], other[1])) > APART);
                self.hold(clear, || format!("flows {} and {} meet", m + 1, n + 1));
            }
        }
    }

    fn walk_text(&mut self, n: usize) {
        let Some(text) = self.texts[n] else { return };
        let path = self.paths[n].clone();
        for corner in path.iter().take(path.len() - 1).skip(1) {
            self.hold(gap(&text, &area_of(*corner, *corner)) > APART, || format!("the text of flow {} covers its corner", n + 1));
        }
        for m in 0..self.lanes.len() {
            let [_, bottom, right, top] = self.lanes[m].1;
            let clear = [bottom, top].iter().all(|y| gap(&text, &[0.0, *y, right, *y]) > APART);
            self.hold(clear, || format!("the text of flow {} covers an edge of lane {m}", n + 1));
        }
        for m in (0..self.paths.len()).filter(|m| *m != n) {
            let clear = self.paths[m].windows(2).all(|leg| gap(&text, &area_of(leg[0], leg[1])) > APART);
            self.hold(clear, || format!("the text of flow {} covers flow {}", n + 1, m + 1));
            let clear = self.texts[m].is_none_or(|other| gap(&text, &other) > APART);
            self.hold(clear, || format!("the texts of flows {} and {} meet", n + 1, m + 1));
        }
    }
}

fn is_boundary(e: &ElementRow) -> bool {
    e.title == BOUNDARY_TIMER.title
}

/// The size of an element: its row's, else a drop's.
fn size_of(e: &ElementRow) -> (f64, f64) {
    e.size.unwrap_or_else(|| crate::stencil::find_master(e.master).map(|m| (m.width, m.height)).expect("a master of the stencil"))
}

/// Where the connection point `point` of `master` is, in shares of the width and the height.
fn point_of(master: &str, point: u32) -> Place {
    let points: &[Place] = match master {
        "bpmn.task" => &[
            (0.0, 0.25),
            (0.0, 0.5),
            (0.0, 0.75),
            (0.25, 1.0),
            (0.5, 1.0),
            (0.75, 1.0),
            (1.0, 0.75),
            (1.0, 0.5),
            (1.0, 0.25),
            (0.75, 0.0),
            (0.5, 0.0),
            (0.25, 0.0),
        ],
        "bpmn.gateway" => &[(0.5, 1.0), (1.0, 0.5), (0.5, 0.0), (0.0, 0.5)],
        "bpmn.data-object" => &[(0.0, 0.5), (0.5, 0.0), (0.5, 1.0), (1.0, 0.5)],
        "bpmn.data-store" => &[(0.0, 0.5), (1.0, 0.5)],
        _ => &[(0.5, 0.5), (0.5, 1.0), (0.0, 0.5), (0.5, 0.0), (1.0, 0.5)],
    };
    points[usize::try_from(point).unwrap()]
}

/// Whether a flow leaves the point `end` upward or downward.
fn leaves_upright(starter: &Starter, end: End) -> bool {
    match end {
        End::Pool(..) => true,
        End::Element(number, point) => matches!(point_of(starter.elements[number - 1].master, point).1, 0.0 | 1.0),
    }
}

fn on(area: &Area, (x, y): Place) -> Place {
    (area[0] + x * (area[2] - area[0]), area[1] + y * (area[3] - area[1]))
}

/// The router's path between two points: straight, or with the one corner that the way it leaves the first gives.
fn path(from: Place, to: Place, upright: bool) -> Vec<Place> {
    if (from.0 - to.0).abs() < APART || (from.1 - to.1).abs() < APART {
        return vec![from, to];
    }
    vec![from, if upright { (from.0, to.1) } else { (to.0, from.1) }, to]
}

/// The place halfway along a path, where its text stands.
fn halfway(path: &[Place]) -> Place {
    let long = |leg: &[Place]| (leg[1].0 - leg[0].0).hypot(leg[1].1 - leg[0].1);
    let mut left = path.windows(2).map(long).sum::<f64>() / 2.0;
    for leg in path.windows(2) {
        let share = left / long(leg);
        if share <= 1.0 {
            return (leg[0].0 + share * (leg[1].0 - leg[0].0), leg[0].1 + share * (leg[1].1 - leg[0].1));
        }
        left -= long(leg);
    }
    path[path.len() - 1]
}

fn area_of(a: Place, b: Place) -> Area {
    [a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)]
}

fn middle(a: &Area) -> Place {
    (f64::midpoint(a[0], a[2]), f64::midpoint(a[1], a[3]))
}

fn inside((x, y): Place, area: &Area) -> bool {
    x > area[0] && x < area[2] && y > area[1] && y < area[3]
}

/// How far apart two areas are, and less than 0 when one is over the other.
fn gap(a: &Area, b: &Area) -> f64 {
    let (x, y) = ((a[0] - b[2]).max(b[0] - a[2]), (a[1] - b[3]).max(b[1] - a[3]));
    if x < 0.0 && y < 0.0 { x.max(y) } else { x.max(0.0).hypot(y.max(0.0)) }
}

/// The least room between `a` and the edges of `around`, and less than 0 when it is past one.
fn room_in(a: &Area, around: &Area) -> f64 {
    (a[0] - around[0]).min(a[1] - around[1]).min(around[2] - a[2]).min(around[3] - a[3])
}

fn rooms_of(starter: &Starter) -> &'static Rooms {
    let rooms = ROOMS.iter().find(|r| r.id == starter.id).unwrap();
    assert_eq!((rooms.names.len(), rooms.texts.len()), (starter.elements.len(), starter.flows.len()), "{}", starter.id);
    rooms
}

fn faults(starter: &Starter, units: Units) -> Vec<String> {
    Laid::new(starter, rooms_of(starter), units).walk(starter)
}

/// `starter` with its element of the number `number` as `change` makes it.
fn with_element(starter: &Starter, number: usize, change: impl FnOnce(&mut ElementRow)) -> Starter {
    let mut elements = starter.elements.to_vec();
    change(&mut elements[number - 1]);
    Starter { elements: Box::leak(elements.into_boxed_slice()), ..*starter }
}

/// The numbers of the elements a sequence flow leads to from the element `number`, and of those it comes from.
fn ways(starter: &Starter, number: usize) -> (Vec<usize>, Vec<usize>) {
    let steps = starter.flows.iter().filter(|f| f.master == "bpmn.sequence-flow").map(|f| match (f.from, f.to) {
        (End::Element(from, _), End::Element(to, _)) => (from, to),
        _ => panic!("{}: a sequence flow takes no pool", starter.id),
    });
    let steps: Vec<(usize, usize)> = steps.collect();
    let out = steps.iter().filter(|(from, _)| *from == number).map(|(_, to)| *to).collect();
    (out, steps.iter().filter(|(_, to)| *to == number).map(|(from, _)| *from).collect())
}

/// The place of the pool each element is in.
fn pools_of(starter: &Starter) -> Vec<usize> {
    let laid = Laid::new(starter, rooms_of(starter), Units::Us);
    laid.lane_of.iter().map(|lane| laid.lanes[*lane].0).collect()
}

fn is_data(e: &ElementRow) -> bool {
    e.master.starts_with("bpmn.data-")
}

#[test]
fn the_processes_are_the_five_templates_after_bpmn_diagram() {
    let templates: Vec<&str> = super::super::registered().iter().map(|t| t.id).skip_while(|id| *id != "bpmn_diagram").skip(1).take(5).collect();
    assert_eq!(STARTERS.map(|s| s.id).to_vec(), templates);
    assert!(starter_of("bpmn_diagram").is_none() && starter_of("").is_none());
}

#[test]
fn everything_of_each_process_keeps_its_distance_on_both_papers() {
    for units in [Units::Us, Units::Metric] {
        for starter in STARTERS {
            assert_eq!(faults(starter, units), Vec::<String>::new(), "{} {units:?}", starter.id);
        }
    }
}

#[test]
fn a_task_moved_onto_its_neighbour_is_found_by_the_walk() {
    let moved = with_element(&purchase_request::STARTER, 6, |e| e.at.0 = 6.3);
    for units in [Units::Us, Units::Metric] {
        let found = faults(&moved, units);
        assert!(found.iter().any(|f| f == "elements 6 and 7 are too near"), "{found:?}");
    }
}

#[test]
fn each_process_has_one_start_and_every_element_is_on_a_path_from_it() {
    for starter in STARTERS {
        let pools = pools_of(starter);
        for pool in pools.iter().copied().collect::<HashSet<_>>() {
            let what = format!("{}, pool {pool}", starter.id);
            let numbers: Vec<usize> = (1..=starter.elements.len()).filter(|n| pools[n - 1] == pool).collect();
            let of = |n: usize| &starter.elements[n - 1];
            let starts: Vec<usize> = numbers.iter().copied().filter(|n| of(*n).master == "bpmn.start-event").collect();
            assert_eq!(starts.len(), 1, "{what}: one start event");
            let (mut reached, mut ahead) = (HashSet::new(), starts);
            while let Some(n) = ahead.pop() {
                if reached.insert(n) {
                    ahead.extend(ways(starter, n).0);
                    // A timer on the edge of a task starts a path beside it.
                    ahead.extend(numbers.iter().copied().filter(|m| is_boundary(of(*m)) && *m == n + 1));
                }
            }
            for n in numbers.iter().copied().filter(|n| !is_data(of(*n))) {
                assert!(reached.contains(&n), "{what}: element {n} is on no path from the start");
            }
        }
    }
}

#[test]
fn the_flows_keep_the_rules_of_the_notation() {
    for starter in STARTERS {
        let pools = pools_of(starter);
        let pool_of = |end: End| match end {
            End::Element(number, _) => pools[number - 1],
            End::Pool(n, _) => n,
        };
        for (n, flow) in starter.flows.iter().enumerate() {
            let what = format!("{}, flow {}", starter.id, n + 1);
            let ends = [flow.from, flow.to].map(|end| if let End::Element(number, _) = end { Some(&starter.elements[number - 1]) } else { None });
            let same = pool_of(flow.from) == pool_of(flow.to);
            match flow.master {
                "bpmn.sequence-flow" => {
                    assert!(same && ends.iter().all(|e| e.is_some_and(|e| !is_data(e))), "{what} stays in its pool and takes no data")
                }
                "bpmn.message-flow" => {
                    assert!(!same && !flow.text.is_empty(), "{what} joins two pools and names its message");
                    assert!(ends.iter().flatten().all(|e| !is_data(e) && e.master != "bpmn.gateway"), "{what} takes no gateway and no data");
                }
                _ => assert_eq!(ends.iter().flatten().filter(|e| is_data(e)).count(), 1, "{what} joins an activity and its data"),
            }
        }
    }
}

#[test]
fn the_events_and_the_gateways_keep_the_rules_of_the_notation() {
    for starter in STARTERS {
        for (n, e) in starter.elements.iter().enumerate() {
            let what = format!("{}, element {}", starter.id, n + 1);
            let (out, into) = ways(starter, n + 1);
            let texts: Vec<&str> =
                starter.flows.iter().filter(|f| matches!(f.from, End::Element(from, _) if from == n + 1)).map(|f| f.text).collect();
            match e.master {
                "bpmn.start-event" => assert!(!out.is_empty() && into.is_empty(), "{what}: a start has a way out and none in"),
                "bpmn.end-event" => assert!(out.is_empty() && !into.is_empty(), "{what}: an end has a way in and none out"),
                "bpmn.intermediate-event" => {
                    assert!(out.len() == 1 && into.is_empty() == is_boundary(e), "{what}: both ways in the flow, and none in on an edge");
                }
                "bpmn.gateway" => assert!((out.len() > 1) != (into.len() > 1), "{what}: a gateway splits the flow or joins it"),
                _ => {}
            }
            if e.title == EXCLUSIVE_GATEWAY.title {
                assert!(e.text.ends_with('?') && texts.iter().all(|t| !t.is_empty()), "{what}: a question, and an answer on each way out");
            }
            if e.title == EVENT_GATEWAY.title {
                assert!(texts.iter().all(|t| t.is_empty()), "{what}: no condition after an event-based gateway");
                for next in out {
                    let waits = [RECEIVE_TASK.title, TIMER_EVENT.title].contains(&starter.elements[next - 1].title);
                    assert!(waits && ways(starter, next).1.len() == 1, "{what}: element {next} waits for something and has no other way in");
                }
            }
        }
    }
}

#[test]
fn no_two_elements_of_a_pool_share_a_name_and_each_has_a_title_that_is_not_its_text() {
    for starter in STARTERS {
        let mut seen = HashSet::new();
        for (e, pool) in starter.elements.iter().zip(pools_of(starter)) {
            assert!(e.text.is_empty() || seen.insert((pool, e.text)), "{}: `{}` twice", starter.id, e.text);
            assert!(!e.title.is_empty() && e.title != e.text, "{}: `{}`", starter.id, e.text);
        }
    }
}

/// The content is a constant, and is held under the caps of a command script all the same.
#[test]
fn the_content_of_each_process_is_under_the_caps_of_a_command_script() {
    for starter in STARTERS {
        let pools: usize = starter.pools.iter().map(|pool| 7 + 3 * pool.lanes.len()).sum();
        let elements: usize = starter.elements.iter().map(|e| 4 + e.data.len() + usize::from(e.attach.is_some())).sum();
        let steps = pools + elements + 4 * starter.flows.len() + 1;
        assert!(steps < super::super::sample::MAX_STEPS, "{}: {steps} steps", starter.id);
        let texts = starter.elements.iter().map(|e| e.text.len() + e.title.len()).chain(starter.flows.iter().map(|f| f.text.len()));
        let bytes = starter.shows.len() + texts.sum::<usize>();
        assert!(bytes < super::super::sample::MAX_LINE_BYTES, "{}: {bytes} bytes of words", starter.id);
    }
}

/// A table that names a master that does not exist stops at that shape, in words.
#[test]
fn a_table_that_names_no_master_is_refused_at_that_shape() {
    let broken = with_element(&leave_request::STARTER, 3, |e| e.master = "bpmn.no-such-master");
    let mut s = Session::new();
    s.execute("file.new", &serde_json::json!({ "units": "us" })).unwrap();
    let why = draw("file.new", &mut s, &broken, Units::Us, Lang::EN).unwrap_err().to_string();
    assert!(why.contains("no master `bpmn.no-such-master`"), "{why}");
}
