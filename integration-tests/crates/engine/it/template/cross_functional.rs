//! What a new drawing from the Cross-Functional Flowchart template holds on its page: one structure of two lanes and
//! one phase in both units, six shapes, the lanes in the reference's sizes, centred across the page with the frame's top edge on the top margin. How deep the band of the phases
//! is, where along them the first phase begins and how much wider than its lanes the frame is are the lanes' own rules, not the template's, so no test here holds them.

use std::collections::BTreeSet;

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::container::container::boxed;
use crate::draw::container::lanes::swimlane::structure;
use crate::draw::relayout::relayout::page_cell;
use crate::draw::shapes::edit::{doc, route};
use crate::{check_session, run};

const MM: f64 = 1.0 / 25.4;

const US: Expected = Expected { units: "us", page: (11.0, 8.5), margin: 0.25, lane: (10.5, 1.25), heading: 0.5 };

const METRIC: Expected =
    Expected { units: "metric", page: (297.0 * MM, 210.0 * MM), margin: 10.0 * MM, lane: (277.0 * MM, 30.0 * MM), heading: 10.0 * MM };

/// The four kinds of the template with the steps and the connectors of each one's sample: the first holds its lanes alone.
const KINDS: [(&str, usize, usize); 4] = [("cross_functional", 0, 0), ("horizontal", 6, 6), ("shared_process", 8, 8), ("vertical", 11, 12)];

/// What a new drawing holds in one unit system, in paper inches.
struct Expected {
    units: &'static str,
    page: (f64, f64),
    margin: f64,
    /// A lane's length and thickness.
    lane: (f64, f64),
    /// How high the frame's title bar is.
    heading: f64,
}

fn started(units: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "cross_functional_flowchart", "units": units}));
    s
}

fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() < 1.0e-6, "{what}: got {got}, want {want}");
}

/// A box as `swimlane.info` tells it: `[left, bottom, right, top]` in inches.
fn rect(part: &Json) -> [f64; 4] {
    let r = part["rect"].as_array().unwrap();
    [r[0].as_f64().unwrap(), r[1].as_f64().unwrap(), r[2].as_f64().unwrap(), r[3].as_f64().unwrap()]
}

fn parts(structure: &Json, list: &str) -> Vec<Json> {
    structure[list].as_array().unwrap().clone()
}

fn shapes(s: &Session) -> usize {
    doc(s).page(1).unwrap().shapes.iter().count()
}

/// The lanes, the phase and the frame of a new drawing of `want`, on its page with its margin.
fn assert_start(want: &Expected) {
    let mut s = started(want.units);
    let what = want.units;
    let found = run(&mut s, "swimlane.info", json!({}));
    assert_eq!(found["structures"].as_array().unwrap().len(), 1, "{what}: one structure");
    let st = structure(&mut s);
    assert_eq!(st["orientation"], "horizontal", "{what}");
    assert_eq!(parts(&st, "lanes").len(), 2, "{what}: two lanes");
    assert_eq!(parts(&st, "phases").len(), 1, "{what}: one phase");
    assert_eq!(shapes(&s), 6, "{what}: the frame, the two lists, two lanes and one phase");

    let (width, height) = want.page;
    let (length, thickness) = want.lane;
    let lanes: Vec<[f64; 4]> = parts(&st, "lanes").iter().map(rect).collect();
    for (at, lane) in lanes.iter().enumerate() {
        near(&format!("{what}: lane {at}'s length"), lane[2] - lane[0], length);
        near(&format!("{what}: lane {at}'s thickness"), lane[3] - lane[1], thickness);
        near(&format!("{what}: lane {at} from the left edge"), lane[0], want.margin);
        near(&format!("{what}: lane {at} across the middle"), f64::midpoint(lane[0], lane[2]), width / 2.0);
    }
    near(&format!("{what}: the second lane lies under the first"), lanes[1][3], lanes[0][1]);

    let frame = rect(&st);
    near(&format!("{what}: the frame's top edge is on the top margin"), frame[3], height - want.margin);
    near(&format!("{what}: the frame's right edge is on the right margin"), frame[2], width - want.margin);
    near(&format!("{what}: the frame ends under the last lane"), frame[1], lanes[1][1]);
    assert!(frame[0] >= 0.0 && frame[1] > height * 0.5, "{what}: the frame is on the page and leaves its lower half free: {frame:?}");
    let phase = rect(&parts(&st, "phases")[0]);
    near(&format!("{what}: the phase starts under the title bar"), phase[3], height - want.margin - want.heading);
    near(&format!("{what}: the phase ends where the lanes end"), phase[2], width - want.margin);
    assert_eq!(check_session(&s), Ok(()), "{what}");
}

#[test]
fn a_us_drawing_starts_with_two_lanes_of_10_5_by_1_25_inches_and_one_phase_six_shapes() {
    assert_start(&US);
}

#[test]
fn a_metric_drawing_starts_with_two_lanes_of_277_by_30_mm_and_one_phase_six_shapes() {
    assert_start(&METRIC);
}

#[test]
fn a_new_drawing_holds_the_page_the_theme_and_the_stencils_of_each_unit_system_and_six_shapes() {
    // The metric page is 297 by 210 mm, the US one 11 by 8.5 in, each at 1:1 with RouteStyle 6, the theme Fernwood and two stencils in their order.
    for want in [&METRIC, &US] {
        let mut s = started(want.units);
        let what = want.units;
        let page = run(&mut s, "page.setup", json!({}));
        near(&format!("{what}: the page's width"), page["width"].as_f64().unwrap(), want.page.0);
        near(&format!("{what}: the page's height"), page["height"].as_f64().unwrap(), want.page.1);
        near(&format!("{what}: a drawing at 1:1"), page["drawing"]["units_per_inch"].as_f64().unwrap(), 1.0);
        assert_eq!(doc(&s).pages.len(), 1, "{what}");
        assert_eq!(&*doc(&s).pages.iter().next().unwrap().name, "Page-1", "{what}");
        assert_eq!(page_cell(doc(&s), "RouteStyle"), Some(6.0), "{what}");
        assert_eq!(run(&mut s, "theme.list", json!({}))["page"]["theme"], "fernwood", "{what}");
        let listed = run(&mut s, "stencil.list", json!({}));
        let open: Vec<&str> = listed["stencils"].as_array().unwrap().iter().map(|x| x["id"].as_str().unwrap()).collect();
        assert_eq!(open, ["flowchart", "cross-functional"], "{what}");
        assert_eq!(shapes(&s), 6, "{what}: the lanes are all the drawing holds");
    }
}

#[test]
fn a_new_drawing_has_auto_size_on_takes_a_lane_and_a_phase_by_command_and_has_no_step_to_undo() {
    for want in [&METRIC, &US] {
        let mut s = started(want.units);
        let what = want.units;
        assert_eq!(run(&mut s, "page.setup", json!({}))["auto_size"], true, "{what}");
        assert!(s.execute("edit.undo", &json!({})).is_err(), "{what}: what the template holds is not an undo step");
        assert_eq!(shapes(&s), 6, "{what}");
        run(&mut s, "swimlane.insert", json!({}));
        run(&mut s, "swimlane.insert_phase", json!({}));
        let st = structure(&mut s);
        assert_eq!((parts(&st, "lanes").len(), parts(&st, "phases").len()), (3, 2), "{what}");
        assert_eq!(shapes(&s), 8, "{what}");
        for lane in parts(&st, "lanes").iter().map(rect) {
            near(&format!("{what}: a new lane is as thick as the others"), lane[3] - lane[1], want.lane.1);
        }
        near(&format!("{what}: a third lane fits on the page"), run(&mut s, "page.setup", json!({}))["height"].as_f64().unwrap(), want.page.1);
        assert_eq!(check_session(&s), Ok(()), "{what}");
    }
}

/// Whether the box `inner` lies in the box `outer`, both `[left, bottom, right, top]` in inches.
fn holds(outer: [f64; 4], inner: [f64; 4]) -> bool {
    let eps = 1.0e-6;
    inner[0] >= outer[0] - eps && inner[1] >= outer[1] - eps && inner[2] <= outer[2] + eps && inner[3] <= outer[3] + eps
}

#[test]
fn in_each_kind_and_unit_system_every_step_stands_in_its_lane_and_every_connector_stays_in_the_frame() {
    for units in ["us", "metric"] {
        for (kind, steps, links) in KINDS {
            let what = format!("{kind}, {units}");
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({"template": "cross_functional_flowchart", "units": units, "variant": kind}));
            let st = structure(&mut s);
            let frame = rect(&st);
            let lanes: Vec<[f64; 4]> = parts(&st, "lanes").iter().map(rect).collect();
            let d = doc(&s);
            let page = d.page(1).unwrap();
            // The steps are the shapes with a master: the parts of the structure and the connectors have none.
            let made: Vec<u32> = page.shapes.iter().filter(|sh| sh.master.is_some()).map(|sh| sh.id).collect();
            assert_eq!(made.len(), steps, "{what}: the steps");
            let mut across_two = 0;
            for id in made {
                let (left, bottom, right, top) = boxed(d, id);
                let step = [left, bottom, right, top];
                if lanes.iter().filter(|lane| holds(**lane, step)).count() == 1 {
                    continue;
                }
                // One step of Shared Process is drawn across two lanes that lie side by side.
                let pair = lanes.windows(2).any(|two| {
                    let (a, b) = (two[0], two[1]);
                    holds([a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])], step)
                });
                assert!(kind == "shared_process" && pair, "{what}: step {id} at {step:?} stands in no lane of {lanes:?}");
                across_two += 1;
            }
            assert_eq!(across_two, usize::from(kind == "shared_process"), "{what}: the step two lanes share");
            let joined: BTreeSet<u32> = page.connects.iter().map(|c| c.from_sheet).collect();
            assert_eq!(joined.len(), links, "{what}: the connectors");
            for id in joined {
                for (x, y) in route(d, id) {
                    assert!(holds(frame, [x, y, x, y]), "{what}: connector {id} leaves the frame {frame:?} at ({x}, {y})");
                }
            }
        }
    }
}
